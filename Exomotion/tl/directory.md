[English](../directory.md) · **Tagalog**

<img src="../assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Mga gabay](README.md#guide)　 /　 [Mga larawan](gallery.md)

# Hanapan ng effects

**Hanapin muna ang resulta na gusto mo.** Halimbawa, para sa lumalabong gilid, tingnan ang Blur. Kung gusto mong mawala ang background, pumunta sa Keying. Puwede ring gamitin ang Find sa browser at i-type ang eksaktong pangalan.

Sa editor, piliin ang layer at buksan ang **Effects → Add Effect**. I-search ang pangalan at gamitin ang **Try on layer**. [Sundan ang halimbawa sa Buwan](effects.md).

- **Artwork** ang nakikitang hugis, larawan o title. Para sa **text**, panatilihing editable ang mga salita. Para sa variable font weight, pumili ng font na may weight axis.
- Kung kailangan ng **guide** o ibang layer, ilagay ang pangalawang layer sa ilalim mismo ng babaguhin.
- Ang **✱** ay experimental. Subukan muna sa maikling export. Ang mga nakalistang control ay panimula lang. Nasa app ang buong panel.
- Kasama sa 251 entry ang mga lumang 3D effect. May 12 kategorya sa browser. Hiniwalay natin ang ilang gamit dito para madaling hanapin. Pareho sa app ang pangalan ng effect at ng mga control. Piliin ang English para sa mas detalyadong paglalarawan.

[Blur](#blur) · [Color and light](#color-and-light) · [Distortion](#distortion) · [Procedural](#procedural) · [3D](#3d) · [Transform](#transform) · [Movement](#movement) · [Drawing and edge](#drawing-and-edge) · [Matte](#matte) · [Keying](#keying) · [Opacity](#opacity) · [Repeat](#repeat) · [Text](#text) · [Other](#other)

## Blur

Para lumambot ang larawan, magsimula sa mababang Strength.

| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **Beat Blur** ✱ | artwork | Saglit na lumalabo mula sa gitna sa bawat beat. Itugma ang BPM at Offset sa tugtog. | Strength, Decay, Beats |
| **Blur** ✱ | artwork | Pinapalambot ang buong larawan. Piliin ang Box para sa pantay na halo sa loob ng parisukat. | Strength, Shape, Iterations |
| **Box Blur** | artwork | Pinaghahalo ang kulay sa loob ng parihaba. Itaas ang Strength para lumawak ang sakop. | Strength<br>Subukan ang **Soft focus** |
| **Chromatic Vortex Blur** ✱ | artwork | Hinihiwalay ang mga kulay sa magkakaibang kurbadong daan. | Center, Strength, Radius |
| **Chromatic Zoom Blur** ✱ | artwork | Sa pag-zoom, papasok ang bughaw at palabas ang pula. | Center, Strength, Adaptive |
| **Denoise** ✱ | artwork | Binabawasan ang butil sa larawan habang pinananatili ang linaw ng mga gilid. | Strength, Radius, Detail |
| **Directional Blur** ✱ | artwork | Pinapalabo ang larawan sa direksiyong pinili mo sa Angle. | Strength, Angle |
| **Gaussian Blur** ✱ | artwork | Malambot ang pagkalabo. Strength ang nagtatakda kung gaano ito kalawak. | Strength |
| **Inner Blur** ✱ | artwork | Pinapalabo ang loob habang malinaw pa rin ang tabas. | Strength, Iterations |
| **Lens Blur** ✱ | artwork | Pinananatiling malinaw ang gitna habang lumalabo ang paligid. | Center, Strength, Radius |
| **Linear Streaks** ✱ | artwork | Gumagawa ng mahahabang guhit sa napiling anggulo para sa bawat kulay. | Strength, Angle, Alpha |
| **Mask Blur** ✱ | artwork | Pinapalabo ang nasa likod sa loob ng hugis. Mas matindi ang epekto sa maliwanag na bahagi ng mask. | Strength, Channel |
| **Mosaic** ✱ | artwork | Hinahati ang larawan sa mga parisukat na may tig-isang kulay mula sa laman ng bawat isa. | Size, Offset |
| **Motion Blur** ✱ | artwork | Sinusundan ng pagkalabo ang paglipat, pag-ikot at paglaki ng layer sa pagitan ng mga key. | Tune, Position, Scale |
| **Sharpen** ✱ | artwork | Pinatitingkad ang maliliit na detalye gamit ang mga katabing pixel. | Strength, Radius |
| **Smear** ✱ | artwork | Hinihila ang larawan sa iisang direksiyon na parang mabilis itong gumalaw. | Direction, Length |
| **Spin Blur** ✱ | artwork | Pinapalabo nang paikot sa napiling sentro. | Center, Angle |
| **Spin Streaks** ✱ | artwork | Gumagawa ng mga arkong bakas mula sa mga pinaikot na kopya. | Center, Sweep, Alpha |
| **Streak Strips** ✱ | image or video | Hinahati sa magkakapantay na piraso at binabanat ang isang linya sa bawat piraso. | Count, Angle, Phase |
| **Swirl Blur** ✱ | artwork | Pinapaikot ang pagkalabo na parang ipuipo. Pinakamalakas ito sa gitna. | Center, Strength, Radius |
| **True Motion Blur** ✱ | artwork | Pinagsasama ang ilang sandali ng aktuwal na paglipat, pag-ikot at pagbabago ng laki. | Shutter Angle, Samples |
| **Unsharp Mask** ✱ | artwork | Pinatatalas ang detalye sa pamamagitan ng paghahambing sa malabong kopya. | Strength, Amount, Threshold |
| **Warp Blur** ✱ | artwork | Binabanat ang bawat bahagi sa bahagyang naiibang direksiyon para magmukhang umaagos. | Parallax, Offset, Strength |
| **Zoom Blur** ✱ | artwork | Pinapalabo ang larawan sa mga linyang nagmumula sa isang punto. | Center, Strength, Adaptive |
| **Zoom Streaks** ✱ | artwork | Lumilikha ng mga guhit palabas mula sa sentro gamit ang mga kopyang iba-iba ang laki. | Center, Strength, Alpha |

[↑ Balik sa listahan](directory.md)

## Color and light

Tingnan ang pinakamadilim at pinakamaliwanag na bahagi ng footage.


| [Desktop ↗](../images/desktop/category-color.webp) | [Mobile ↗](../images/mobile/category-color.webp) |
| :---: | :---: |
| [<img src="../images/desktop/category-color.webp" width="640" alt="desktop · Mga pagpipilian sa Color and light sa Effect Browser">](../images/desktop/category-color.webp) | [<img src="../images/mobile/category-color.webp" width="188" alt="mobile layout · Mga pagpipilian sa Color and light sa Effect Browser">](../images/mobile/category-color.webp) |

*Mga pagpipilian sa Color and light sa Effect Browser.*


| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **Beat Flash** ✱ | artwork | Nagpapakislap ng kulay sa bawat beat. Itapat ang unang kislap gamit ang Offset. | Strength, Color, Decay |
| **Beat Glow** ✱ | artwork | Nagdadagdag ng makulay na liwanag sa palibot ng maliwanag na bahagi sa bawat beat. | Strength, Threshold, Radius |
| **Beat Pulse** ✱ | artwork | Binabago ang liwanag sa bawat beat. Gumamit ng negatibong Strength para magpadilim. | Strength, Decay, Beats |
| **Beat RGB Split** ✱ | artwork | Pinaghihiwalay ang pula at bughaw sa magkasalungat na direksiyon sa bawat beat. | Strength, Angle, Decay |
| **Brightness / Contrast** | artwork | Inaayos ang liwanag at ang agwat ng madilim at maliwanag na bahagi. | Brightness, Contrast, Style<br>Subukan ang **Brighten** |
| **Bump Map** ✱ | artwork | Ginagawang tila nakaumbok ang mga bahagi ng larawan batay sa liwanag nito. | Light Angle, Height, Ambient |
| **Bump Map** ✱ | artwork | Gumagamit ng liwanag mula sa layer o background bilang gabay sa paglikha ng umbok. | Bump map, Fill, Fill Color |
| **Cartoon** ✱ | artwork | Pinapasimple ang mga kulay at ginuguhitan ang mga gilid na parang kartun. | Strength, Color |
| **Color Adjust** ✱ | artwork | Sabay na inaayos ang liwanag, contrast, saturation at vibrance. | Brightness, Contrast, Saturation |
| **Color Balance** ✱ | artwork | Hiwalay na inaayos ang pula, berde at bughaw sa anino, gitnang tono at matitingkad na bahagi. | C/R, M/G, Y/B |
| **Color Temperature** ✱ | image or video | Ginagawang mas mainit o malamig ang kulay ng ilaw gamit ang kelvin. | Temperature, Strength |
| **Color Tune** ✱ | image or video | Itinatama ang tono ng larawan o video gamit ang Lift, Gamma, Gain at Offset. | Lift, Gamma, Gain |
| **Colorize** ✱ | artwork | Kinukulayan ang larawan nang hindi binabago ang orihinal na liwanag. | Tint |
| **Dark Glow** ✱ | artwork | Ikinakalat ang madidilim na bahagi sa ibabaw ng maliwanag na bahagi. | Diffusion, Threshold, Color |
| **Deep Glow** ✱ | artwork | Lumilikha ng matinding ningning sa gitna na unti-unting lumalambot sa malayo. | Radius, Exposure, Intensity |
| **Difference** ✱ | artwork | Ipinakikita ang pagkakaiba ng kulay ng layer at ng nasa likod nito. | Amount |
| **Drop Shadow** ✱ | artwork | Naglalagay ng malambot na anino sa likod ng hugis. Ilipat ito gamit ang Offset. | Color, Opacity, Softness |
| **Duotone** ✱ | artwork | Gumagamit ng dalawang kulay para sa madilim at maliwanag na bahagi ng larawan. | Contrast, Amount, Shadow Color |
| **Exposure / Gamma** | image or video | Inaayos ang liwanag ng larawan o video sa Exposure, ang gitnang tono sa Gamma at ang pangkalahatang antas sa Offset. | Exposure, Gamma, Offset<br>Subukan ang **One stop brighter** |
| **Four-color Gradient** ✱ | artwork | Pinaghahalo ang apat na kulay na maaari mong ilagay sa magkakaibang punto. | Color 1, Position 1, Color 2 |
| **Gradient Map** ✱ | artwork | Pinapalitan ang dilim at liwanag ng dalawang napiling kulay at ng mga timpla sa pagitan. | Color 1, Color 2 |
| **Gradient Overlay** ✱ | artwork | Nagpapatong ng dalawang kulay na unti-unting nagsasama sa napiling hugis. | Color 1, Color 2, Angle |
| **HSL** ✱ | artwork | Inaayos ang kulay, tindi at liwanag ng isang pangkat ng mga kulay nang hiwalay sa iba. | Color, Hue, Saturation |
| **Highlights and Shadows** ✱ | artwork | Binabawi ang detalye sa sobrang liwanag o dinaragdagan ang lalim ng mga anino. | Highlights, Shadows |
| **Hot Color** ✱ | artwork | Gumagamit ng magkaibang kulay sa anino at liwanag para magmukhang mapa ng init. | Color, Tint |
| **Hue & Saturation** ✱ | artwork | Iniikot ang mga kulay sa color wheel at kinokontrol ang tindi ng mga ito. | Hue, Saturation, Vibrance |
| **Hue Shift** ✱ | artwork | Sabay na inililipat ang lahat ng kulay sa color wheel. | Hue Shift |
| **Invert** | artwork | Binabaligtad ang mga channel ng kulay. Piliin kung gaano kalakas ang paghahalo. | Amount, Invert Alpha, Red |
| **Levels** ✱ | artwork | Itinatakda kung aling tono ang magiging itim, puti at nasa gitna. | Input Black, Input White, Gamma |
| **Light Glow** ✱ | artwork | Nagpapakinang ng mga bahaging mas maliwanag sa napiling antas. | Diffusion, Threshold, Intensity |
| **Long Shadow** ✱ | artwork | Naglalagay ng mahahaba at magkakapantay na anino sa likod ng hugis. | Size, Angle, Color |
| **Palette Map** ✱ | artwork | Pinipili ang pinakamalapit na kulay mula sa isang palette o hanggang walong sariling kulay. | Palette, Alpha, Color 1 |
| **Posterize** ✱ | artwork | Hinahati ang bawat channel sa ilang antas para magmukhang patong-patong ang kulay. | Steps, Offset, Style |
| **RGB Gamma** ✱ | artwork | Hiwalay na binabago ang kurba ng pula, berde at bughaw. | Red Gamma, Green Gamma, Blue Gamma |
| **RGB Mixer** ✱ | artwork | Binubuo muli ang bawat kulay mula sa iba-ibang timpla ng tatlong RGB channel. | Red, Green, Blue |
| **RGB Split** ✱ | artwork | Iniiwan sa lugar ang isang channel habang inililihis ang dalawa pa. | Strength, Angle, Center |
| **Radial Shadow** ✱ | artwork | Gumagawa ng mahahabang aninong kumakalat mula sa isang punto. | Light, Size, Color |
| **Rays** ✱ | artwork | Nagpapalabas ng mga sinag mula sa maliwanag na bahagi ng larawan. | Center, Length, Intensity |
| **Replace Color** ✱ | artwork | Pinapalitan ang isang kulay. Alpha ang lakas ng kapalit. | Replace Color, New Color, Threshold |
| **Retro Dither** ✱ | artwork | Ginagawang tila lumang pixel art ang larawan gamit ang limitadong palette at mga tuldok. | Palette, Dither, Strength |
| **Saturation / Vibrance** ✱ | artwork | Inaayos ang tindi ng kulay. Subukan ang Vibrance para sa mas banayad na pagbabago. | Saturation, Vibrance |
| **Sepia** ✱ | artwork | Nagbibigay ng mainit na kayumangging tono na parang lumang litrato. | Amount |
| **Soft Glow** ✱ | artwork | Pinapatungan ng malambot at maliwanag na kopya ang larawan para sa banayad na ningning. | Diffusion, Brightness, Contrast |
| **Solid Color** ✱ | artwork | Naglalagay ng iisang kulay habang pinananatili ang hugis ng layer. | Color, Alpha, Blending Mode |
| **Spectral Map** ✱ | artwork | Kinukulayan ang larawan ayon sa liwanag gamit ang tatlong kulay. | Phase, Repeat, Alpha |
| **Spot Color** ✱ | artwork | Iniiwan ang isang kulay at pinapaputla ang iba. | Color, Threshold, Feather |
| **Threshold** ✱ | artwork | Hinahati sa purong itim at puti ayon sa napiling antas ng liwanag. | Threshold, Feather, Invert |
| **Tint** ✱ | artwork | Pinagtitimpla ang kulay ng anino at liwanag ayon sa orihinal na tono. | Amount, Shadow Color, Highlight Color |
| **Warm Glow** ✱ | artwork | Pinagsasama ang larawan at malabong kopya nito para sa mas mainit na kinang. | Level, Mask, Mask Position |

[↑ Balik sa listahan](directory.md)

## Distortion

Subukan sa hugis na may tuwid na gilid para makita ang pagbaluktot.


| [Desktop ↗](../images/desktop/category-distort.webp) | [Mobile ↗](../images/mobile/category-distort.webp) |
| :---: | :---: |
| [<img src="../images/desktop/category-distort.webp" width="640" alt="desktop · Mga pagpipilian sa Distortion sa Effect Browser">](../images/desktop/category-distort.webp) | [<img src="../images/mobile/category-distort.webp" width="188" alt="mobile layout · Mga pagpipilian sa Distortion sa Effect Browser">](../images/mobile/category-distort.webp) |

*Mga pagpipilian sa Distortion sa Effect Browser.*


| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **360º Reorient Sphere** ✱ | image or video | Iniikot ang buong 360° panorama para maituwid ang abot-tanaw. | Orientation, Rotation, Yaw |
| **360º Viewer** ✱ | image or video | Pumili ng bahagi ng panorama na titingnan mula sa isang virtual na camera. | Orientation, Rotation, Distance |
| **Beat Glitch** ✱ | artwork | Hinahati at inililihis ang mga piraso at kulay sa bawat beat. | Strength, Slices, Decay |
| **Bend** ✱ | artwork | Binabaluktot ang layer sa isang arko habang nakapirmi ang gilid sa Origin. | Origin, Angle, Start |
| **Broken Glass** ✱ | artwork | Binabasag ang larawan na parang salamin mula sa puntong tinamaan. | Debris, Progress, Impact Point |
| **Circular Ripple** ✱ | artwork | Gumagawa ng mga alon mula sa isang punto na parang patak sa tubig. | Center, Frequency, Strength |
| **Curl** ✱ | artwork | Ibinibilot ang isang dulo ng layer habang nananatili sa lugar ang kabila. | Offset, Radius, Curl From |
| **Datamosh** ✱ | artwork | Hinihila ang mga bloke ng larawan para magmukhang sirang video. | Start, End, Intensity |
| **Displacement Map** ✱ | artwork | Ginagamit ang kulay ng layer para ilihis ang nasa likod nito. Nawawala sa view ang gabay. | Offset, X, Y |
| **Fractal Warp** ✱ | artwork | Binabaluktot ang larawan sa magkakapatong na alon para sa apoy, tubig o init. | Magnitude, Intensity, Scale |
| **Glass** ✱ | artwork | Nagiging parang salamin ang hugis at nababaluktot ang tanawin sa likod ng mga gilid. | Bevel, Refraction, Light Angle |
| **Glitch** ✱ | artwork | Gumagalaw nang pahalang ang magkakahiwalay na bloke at kulay. | Intensity, Block Height, Seed |
| **Gradient Displacement** ✱ | artwork | Inililihis ang mga pixel ayon sa pagbabago ng liwanag sa paligid. | Strength, Smoothing |
| **Hexagon Tile Rotate** ✱ | artwork | Iniikot ang laman ng bawat tile na may anim na gilid. | Rotation, Swirl, Offset |
| **Hexagon Tile Shift** ✱ | artwork | Iniuusog ang larawan sa loob ng bawat tile na may anim na gilid. | Strength, Offset, Size |
| **Hexagon Tiling** ✱ | artwork | Inuulit ang gitna ng larawan sa mga heksagon hanggang mapuno ang screen. | Offset, Size, Stretch |
| **Inner Pinch/Bulge** ✱ | artwork | Iniuumbok o kinukurot ang larawan sa loob ng napiling bilog. | Center, Strength, Radius |
| **Kaleidoscope** ✱ | artwork | Inuulit at sinasalamin ang mga hiwa sa paligid ng isang punto. | Reflections, Center, Angle |
| **Liquid Glass** ✱ | artwork | Nagbibigay ng anyong malinaw at bilugang salamin na parang pindutan ng telepono. | Edge, Bend, Frost |
| **Mirror** ✱ | artwork | Sinasalamin ang kalahati ng larawan sa kabilang panig ng napiling linya. | type, Blending Mode, Alpha |
| **Noise Displace** ✱ | artwork | Dahan-dahang inililihis ang mga pixel sa pabago-bagong direksiyon. | Amount, Noise Scale, Animation Speed |
| **Omino Glass** ✱ | artwork | Ginagamit ang liwanag ng layer para baluktutin ang nasa likod na parang salamin. | Bevel, Refraction, Chromatic Aberration |
| **Pinch/Bulge** ✱ | artwork | Positibong Strength ang pang-umbok at negatibo ang pangkurot. | Center, Strength, Radius |
| **Pixelate** ✱ | artwork | Kinukuha ang kulay sa gitna ng bawat kahon para magmukhang malalaking pixel ang larawan. | Size, Stretch, Offset |
| **Polar Coordinates** ✱ | artwork | Ginagawang paikot ang isang tuwid na larawan gamit ang layo at anggulo mula sa gitna. | Angle, Crop, Feather |
| **Polar Displacement Map** ✱ | artwork | Iniikot at hinihila ang nasa likod ayon sa kulay ng gabay na layer. | Angle, Inset/Outset, φ |
| **Puppet Pin** ✱ | artwork | Maglagay ng mga pin at igalaw ang mga ito para yumuko o bumaluktot ang larawan. | Pin 1, Pin 1 Offset, Pin 2 |
| **Ripple** ✱ | artwork | Gumagawa ng magkakasunod na bilog na alon mula sa napiling sentro. | Center, Amplitude, Wavelength |
| **Squeeze** ✱ | artwork | Sinisiksik ang gitna sa positibong Strength at pinalalapad sa negatibo. | Strength |
| **Stretch Segment** ✱ | artwork | Pinaghihiwalay ang dalawang bahagi at binabanat ang guhit sa pagitan nila. | Angle, Stretch, Offset |
| **Swirl** ✱ | artwork | Pinipilipit ang larawan nang pinakamalakas malapit sa gitna. | Center, Strength, Radius |
| **Tile Rotate** ✱ | artwork | Iniikot ang larawan sa loob ng bawat kahon ng grid. | Rotation, Offset, Count |
| **Tile Shift** ✱ | artwork | Inililipat ang laman ng bawat kahon ng grid. | Strength, Offset, Count |
| **Tiles** ✱ | artwork | Inuulit ang layer para punuin ang screen. Itaas ang Crop para lumiit ang mga tile. | Crop, Offset, Mirror |
| **Turbulent Displace** ✱ | artwork | Gumagawa ng umaalon na pagbaluktot para sa tubig o apoy. | Parallax, Offset, Strength |
| **VHS** ✱ | artwork | Ginagaya ang lumang videotape gamit ang kumakalat na kulay at mga pahalang na guhit. | Color Bleed, Smear, Scanlines |
| **VR Combined** ✱ | image or video | Iniikot ang panorama. Piliin ang Flatten para tumingin mula sa isang anggulo. | Orientation, Rotation, Flatten |
| **Wave Warp** ✱ | artwork | Binabaluktot sa magkakapantay na alon. Baguhin ang agwat at taas ng mga ito. | Phase, Angle, Spacing |

[↑ Balik sa listahan](directory.md)

## Procedural

Subukan sa bagong rectangle na kasinlaki ng canvas.


| [Desktop ↗](../images/desktop/category-procedural.webp) | [Mobile ↗](../images/mobile/category-procedural.webp) |
| :---: | :---: |
| [<img src="../images/desktop/category-procedural.webp" width="640" alt="desktop · Mga pagpipilian sa Procedural sa Effect Browser">](../images/desktop/category-procedural.webp) | [<img src="../images/mobile/category-procedural.webp" width="188" alt="mobile layout · Mga pagpipilian sa Procedural sa Effect Browser">](../images/mobile/category-procedural.webp) |

*Mga pagpipilian sa Procedural sa Effect Browser.*


| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **Block Noise** ✱ | artwork | Nagpapakurap ng mga bloke na iba-iba ang liwanag. | Size, Stretch, Strength |
| **Checker** ✱ | artwork | Naglalagay ng disenyong parang chessboard o nagbubutas ayon sa mga kahon nito. | Offset, Count, Stretch |
| **Clouds** ✱ | artwork | Naglalagay ng malambot na disenyong parang ulap sa hugis. | Parallax, Offset, Scale |
| **Contour Strips** ✱ | artwork | Gumagawa ng mga patong na parang papel ayon sa liwanag ng larawan. | Count, Height, Angle |
| **Dots** ✱ | artwork | Nagkakalat ng malalambot na tuldok na halos pantay ang pagitan. | Scale, Phase, Radius |
| **Energy Beam** ✱ | artwork | Gumuguhit ng maliwanag na sinag na may malambot na kinang sa pagitan ng dalawang punto. | Start, End, Glow color |
| **Film Grain** ✱ | artwork | Nagdaragdag ng gumagalaw na butil gaya ng sa pelikula. | Amount, Grain Size, Speed |
| **Fractal Ridges** ✱ | artwork | Lumilikha ng matatalim at paikot-ikot na gulod sa loob ng hugis. | Offset, Parallax, Evolution |
| **Grid** ✱ | artwork | Nagpapatong ng grid o nagbubutas sa mga linya nito. | Offset, Spacing, Width |
| **Grunge** ✱ | artwork | Nagbibigay ng gasgas, mantsa at sunog na gilid para magmukhang luma ang larawan. | Strength, Grain, Dirt |
| **Hexagon Array** ✱ | artwork | Pinupuno ang layer ng mga heksagon na may isa hanggang tatlong kulay. | Offset, Size, Stretch |
| **Iridescence** ✱ | artwork | Naglalagay ng dumadaloy na kinang na kulay bahaghari. | Scale, Evolution, Hue Shift |
| **Lens Flare** ✱ | artwork | Gumagawa ng liwanag na may bituin, halo at mga singsing ng repleksiyon. | Center, Radius, Brightness |
| **Lightning** ✱ | artwork | Gumuguhit ng nagsasangang kidlat sa pagitan ng dalawang punto. | Start, End, Width |
| **Noise** ✱ | artwork | Naglalagay ng pinong butil na nagbabago sa bawat frame. | Strength, Monochrome, Freeze |
| **Omino Diffusion+** ✱ | artwork | Gumagamit ng kaunting kulay at ipinapasa ang pagkakaiba sa kalapit na mga pixel. | Angle, Strength, Steps |
| **Particles** ✱ | shape | Nagpapalipad ng mga pirasong gaya ng niyebe, baga o confetti. | Particle, Emitter, Emission<br>Subukan ang **Snow** |
| **Radial Rays** ✱ | artwork | Gumuguhit ng mga sinag na parang araw mula sa isang punto. | Position, Count, Width |
| **Ribbon** ✱ | artwork | Gumuguhit ng umiikot na laso na nagbabago ang lapad. | Magnitude, Frequency, Width |
| **Scanlines** ✱ | artwork | Naglalagay ng pahalang na guhit gaya ng sa lumang monitor. | Line Spacing, Darkness, Roll Speed |
| **Simple Starfield** ✱ | artwork | Nagkakalat ng maliliit na bituin sa iba-ibang layo. | Position, Depth, Scale |
| **Star** ✱ | artwork | Gumuguhit ng isang kumikinang na bituin. | Position, Radius, Brightness |
| **Starfield** ✱ | artwork | Pinupuno ang hugis ng mga bituin para magmukhang malalim ang kalawakan. | Offset, Scale, Brightness |
| **Static** ✱ | artwork | Nagpapakita ng kumikislap na abong butil gaya ng TV na walang signal. | Amount, Size |
| **Stripes** ✱ | artwork | Naglalagay ng mga guhit o nagbubutas ayon sa mga ito. | Count, Width, Angle |
| **Turbulence** ✱ | artwork | Gumagawa ng malambot at magulong padron sa loob ng hugis. | Parallax, Offset, Evolution |
| **Volumetric Clouds** ✱ | artwork | Lumilikha ng mga ulap na may lalim sa 3D. | Camera, Density, Seed |
| **Voronoi Cells** ✱ | artwork | Hinahati ang hugis sa mga selula batay sa pinakamalapit na punto. | Scale, Phase, Line Width |

[↑ Balik sa listahan](directory.md)

## 3D

Para sa bagong edit, buksan ang [Move & Transform → Rotation → 3D Rotation](animation.md) o [3D Studio](studio.md). Nananatili ang mga sumusunod para sa mga lumang project. Nakatago ang mga ito sa Add Effect.


| [Desktop ↗](../images/desktop/category-3d.webp) | [Mobile ↗](../images/mobile/category-3d.webp) |
| :---: | :---: |
| [<img src="../images/desktop/category-3d.webp" width="640" alt="desktop · Walang lumalabas sa lumang 3D category. Gamitin ang Rotation para sa bagong edit">](../images/desktop/category-3d.webp) | [<img src="../images/mobile/category-3d.webp" width="188" alt="mobile layout · Walang lumalabas sa lumang 3D category. Gamitin ang Rotation para sa bagong edit">](../images/mobile/category-3d.webp) |

*Walang lumalabas sa lumang 3D category. Gamitin ang Rotation para sa bagong edit.*


| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **3D Fracture** ✱ | artwork | Binabasag ang layer sa mga pirasong gumagalaw sa 3D. | Progress, Pieces, Seed |
| **3D Scatter** ✱ | artwork | Hinahati sa mga kahon at ikinakalat ang mga ito sa 3D. | Shape, Grid Spacing, Piece Size |
| **Box** ✱ | artwork | Ibinabalot ang larawan sa kahong may naaayos na lapad, taas at lalim. | Orientation, Rotation, Width |
| **Cube** ✱ | artwork | Inilalagay ang larawan sa bawat mukha ng umiikot na kubo. | Orientation, Rotation, Width |
| **Cylinder** ✱ | artwork | Ibinabalot ang larawan sa silindro at sa mga bilog na dulo nito. | Orientation, Rotation, Radius |
| **Ellipsoid** ✱ | artwork | Ibinabalot ang larawan sa bolang puwedeng pisain o patagin. | Orientation, Rotation, Radius |
| **Flip Layer** ✱ | artwork | Ibinabaligtad ang layer na parang baraha. Piliin ang makikita sa likod. | Angle, Axis, Pivot<br>Subukan ang **Flip Horizontal** |
| **Heart** ✱ | artwork | Ginagawang hugis pusong may umbok ang layer. | Orientation, Rotation, Size |
| **Hexagonal Prism** ✱ | artwork | Inilalagay ang larawan sa harap at likod ng prismang may anim na gilid. | Orientation, Rotation, Radius |
| **Hollow Box** ✱ | artwork | Ibinabalot sa kahong bukas ang itaas at ibaba. | Orientation, Rotation, Width |
| **Octahedron** ✱ | artwork | Inilalagay sa walong mukha ng isang octahedron. | Orientation, Rotation, Size |
| **Page Curl** ✱ | artwork | Itinataas at ibinibilot ang sulok na parang paglilipat ng pahina. | Progress, Radius, Angle |
| **Pyramid** ✱ | artwork | Inilalagay sa mga mukha ng piramideng parisukat ang base. | Rotation X, Orientation, Rotation |
| **Raster Extrude** ✱ | artwork | Binibigyan ng kapal at mga gilid ang larawan. | Orientation, Rotation, Width |
| **Ring** ✱ | artwork | Ibinabalot sa singsing na may patag na mukha gaya ng maikling tubo. | Orientation, Rotation, Radius |
| **Spherize** ✱ | artwork | Inilalapat ang larawan sa bola mula sa harap o bilang panorama. | Orientation, Rotation, Radius |
| **Star Polyhedron** ✱ | artwork | Gumagawa ng bituing may mga nakaangat na tagaytay sa magkabilang panig. | Orientation, Rotation, Size |
| **Star Prism** ✱ | artwork | Ginugupit na hugis bituin ang layer at binibigyan ng kapal. | Orientation, Rotation, Size |
| **Three-axis Cross** ✱ | artwork | Inilalapat sa tatlong baras na nagsasalubong sa gitna. | Orientation, Rotation, Size |
| **Torus** ✱ | artwork | Ibinabalot sa bilog na tila donut. | Orientation, Rotation, Radius |
| **Triangular Prism** ✱ | artwork | Inilalapat ang larawan sa prismang tatsulok ang dulo. | Orientation, Radius, Length |
| **Tunnel** ✱ | artwork | Ginagawang dingding ng lagusang tila walang katapusan ang larawan. | Phase, Fog Color, Fog |

[↑ Balik sa listahan](directory.md)

## Transform

Tingnan ang sentro ng ikot bago baguhin ang anggulo.


| [Desktop ↗](../images/desktop/category-move.webp) | [Mobile ↗](../images/mobile/category-move.webp) |
| :---: | :---: |
| [<img src="../images/desktop/category-move.webp" width="640" alt="desktop · Mga pagpipilian sa Transform sa Effect Browser">](../images/desktop/category-move.webp) | [<img src="../images/mobile/category-move.webp" width="188" alt="mobile layout · Mga pagpipilian sa Transform sa Effect Browser">](../images/mobile/category-move.webp) |

*Mga pagpipilian sa Transform sa Effect Browser.*


| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **Auto-Shake** ✱ | artwork or Null | Kusang inaalog ang layer sa loob ng itinakdang saklaw. | Magnitude, Frequency, Evolution |
| **Grow Parts** ✱ | shape | Pinalalaki nang paisa-isa ang mga bahagi ng vector drawing. | Progress, Depth |
| **Morph Path** ✱ | shape with a shape or drawing directly below | Unti-unting binabago ang isang tabas tungo sa isa pa. | Progress |
| **Move Along Path** ✱ | artwork with a visual guide directly below | Iginagalaw ang layer sa tabas ng layer na nasa ibaba mismo nito. | Progress, Orientation, Rotate Automatically |
| **Offset** ✱ | artwork | Iniuusog ang larawan. Lumilitaw sa kabilang gilid ang lumampas. | Offset, Feather, Mask To Layer |
| **Oscillate** ✱ | artwork or Null | Pabalik-balik ang galaw sa napiling anggulo, papalapit at papalayo o paikot. | Direction, Angle, Frequency |
| **Pulse Size** ✱ | artwork or Null | Paulit-ulit na pinalalaki at pinaliliit ang layer na parang tibok. | Frequency, Shrink, Grow |
| **Random Displacement** ✱ | artwork | Inililipat nang maayos pero pabago-bago ang layer. Gamitin ang parehong Seed para ulitin ang galaw. | Magnitude, Evolution, Seed |
| **Random Jitter** ✱ | artwork or Null | Iniuuga nang pabigla-bigla sa napiling direksiyon. | Angle, Frequency, Magnitude |
| **Raster Transform** ✱ | artwork | Inililipat, pinalalaki o iniikot ang larawan pagkatapos malapat ang mga naunang effect. | Scale, Angle, Offset |
| **Scale Assist** | artwork or null controller | Dinadagdagan ang laki sa X, Y o sa parehong direksiyon. | Axis, Scale, Damping |
| **Shake Parts** ✱ | shape | Hiwa-hiwalay na inaalog ang mga bahagi ng vector path. | Magnitude, Evolution |
| **Spin** ✱ | artwork or Null | Tuloy-tuloy na iniikot ang layer. Negatibong bilis ang pabaligtad na ikot. | RPM |
| **Stretch Axis** ✱ | artwork | Binabanat ang layer sa napiling direksiyon. | Scale, Angle, Mask To Layer |
| **Swing** ✱ | artwork or Null | Idinuduyan ang layer sa pagitan ng dalawang anggulo. | Frequency, Angle 1, Angle 2 |

[↑ Balik sa listahan](directory.md)

## Movement

Makikita rin ito sa Move/Transform. I-play ang clip para makita ang pagbabago sa oras.

| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **Beat Rotate** ✱ | artwork | Salit-salitang ikinikiling pakaliwa at pakanan sa bawat beat. | Strength, Alternate, Fill Frame |
| **Beat Shake** ✱ | artwork | Inaalog ang layer sa panibagong direksiyon sa bawat beat. | Strength, Frequency, Decay |
| **Beat Zoom** ✱ | artwork | Inilalapit ang larawan sa bawat beat at dahan-dahang ibinabalik. | Strength, Decay, Beats |
| **Face Tracking** ✱ | video clip with decodable source timeline | Pumili ng malinaw na detalye sa mukha sa unang frame para sundan ang galaw nito. | Zoom, Position, Smoothing |
| **Stabilizer** ✱ | video clip with decodable source timeline | Sinusuri at binabawasan ang pagyanig at pagtagilid ng kuha. | Stabilization |

[↑ Balik sa listahan](directory.md)

## Drawing and edge

Pumili ng layer na may malinaw na outline.


| [Desktop ↗](../images/desktop/category-drawing.webp) | [Mobile ↗](../images/mobile/category-drawing.webp) |
| :---: | :---: |
| [<img src="../images/desktop/category-drawing.webp" width="640" alt="desktop · Mga pagpipilian sa Drawing and edge sa Effect Browser">](../images/desktop/category-drawing.webp) | [<img src="../images/mobile/category-drawing.webp" width="188" alt="mobile layout · Mga pagpipilian sa Drawing and edge sa Effect Browser">](../images/mobile/category-drawing.webp) |

*Mga pagpipilian sa Drawing and edge sa Effect Browser.*


| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **ASCII** ✱ | artwork | Binubuo ang larawan mula sa mga letra at simbolo ayon sa liwanag. | Size, Characters, Custom<br>Subukan ang **Terminal** |
| **CMYK Halftone Dots** ✱ | artwork | Ginagaya ang limbag sa magasin gamit ang mga tuldok ng cyan, magenta, dilaw at itim. | Amount, Strength, Black |
| **Contour Gradient** ✱ | artwork | Nagpapalaganap ng dalawang kulay mula sa gilid ng hugis palabas. | Color 1, Color 2, Width |
| **Contour Lines** ✱ | artwork | Gumuguhit ng magkakasunod na tabas sa paligid ng hugis. | Color, Outset, Width |
| **Drawing Progress** ✱ | drawing or stroked shape | Unti-unting inilalabas ang mga guhit ng drawing o ang tabas ng hugis. | Start, End, Style |
| **Edge Glow** ✱ | artwork | Pinakikinang na parang neon ang mga nakitang gilid. | Threshold, Blur, Smoothing |
| **Electric Edges** ✱ | artwork | Gumuguhit ng kumikislap na kuryente sa paligid ng hugis. | Reach (pixels), Thickness, Detail |
| **Emboss** ✱ | artwork | Pinagmumukhang nakaumbok ang detalye batay sa direksiyon ng ilaw. | Light Angle, Strength |
| **Find Edges** ✱ | artwork | Hinahanap ang biglang pagbabago ng liwanag para maipakita ang mga gilid. | Smoothing, Threshold, Invert |
| **Glow** ✱ | artwork | Nagdaragdag ng kinang na iisang kulay sa labas ng hugis. | Radius, Alpha, Hardness |
| **Glow Scan** ✱ | artwork | Pinakikinang ang linya kung saan tumatawid ang liwanag sa napiling antas. | Threshold, Radius, Feather |
| **Halftone Dots** ✱ | artwork | Ginagawang mga tuldok ang larawan. Mas malaki ang mga ito sa madidilim na bahagi. | Size, Angle, Style |
| **Halftone Lines** ✱ | artwork | Ginagawang mga guhit ang larawan. Mas makapal ang mga ito sa madidilim na bahagi. | Amount, Strength, Angle |
| **Inner Glow** ✱ | artwork | Naglalagay ng kinang sa loob ng mga gilid. | Size, Intensity, Color |
| **Light Sweep** ✱ | artwork | Nagpapadaan ng malambot na banda ng liwanag sa larawan. | Angle, Width, Softness |
| **Outline** ✱ | artwork | Gumuguhit ng iisang kulay sa labas ng hugis. | Width, Color, Style |
| **Pixel Tiles** ✱ | artwork | Binubuo muli ang larawan mula sa mga tile na may maliliit na disenyong pixel. | Pattern, Tone From, Tile Size |
| **Roughen Edges** ✱ | artwork | Ginagawang magaspang ang gilid na parang pinunit na papel. | Strength, Evolution, Detail |
| **Smooth Bevel** ✱ | artwork | Binibilog at iniilawan ang gilid para magmukhang nakaangat. | Radius, Light Angle, Depth |
| **Smooth Edges** ✱ | artwork | Pinakikinis ang mga sulok at magagaspang na gilid ng hugis. | Strength, Mask To Layer |
| **Stroke Color** ✱ | drawing or stroked shape | Pinapalitan ang kulay ng tabas ng hugis o mga guhit ng drawing. | Color |
| **Stroke Taper** ✱ | drawing or stroked shape | Pinaninipis ang dulo ng mga guhit hanggang maging matulis. | Start, End, Squeeze |

[↑ Balik sa listahan](directory.md)

## Matte

Maglagay ng ibang kulay sa ilalim para makita kung anong bahagi ang natanggal.


| [Desktop ↗](../images/desktop/category-key.webp) | [Mobile ↗](../images/mobile/category-key.webp) |
| :---: | :---: |
| [<img src="../images/desktop/category-key.webp" width="640" alt="desktop · Mga pagpipilian sa Matte sa Effect Browser">](../images/desktop/category-key.webp) | [<img src="../images/mobile/category-key.webp" width="188" alt="mobile layout · Mga pagpipilian sa Matte sa Effect Browser">](../images/mobile/category-key.webp) |

*Mga pagpipilian sa Matte sa Effect Browser.*


| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **Advanced Chroma Key** ✱ | artwork | Pumili ng hanggang apat na kulay at itakda kung alin ang aalisin o iiwan. | Color 1, Mode, Color |
| **Chroma Key** | artwork | Inaalis ang napiling kulay, gaya ng berde sa green screen. | Key Color, Threshold, Feather |
| **Key Spill Cleaner** ✱ | artwork | Pinapalitan ang natirang kulay sa gilid ng kulay mula sa loob ng subject. | Strength |
| **Luma Key** ✱ | artwork | Inaalis ang madilim o maliwanag na bahagi ayon sa napiling antas. | Low, High, Feather |
| **Luma Stamper** ✱ | artwork | Ginagawang iisang kulay ang larawan. Ang dating liwanag ang nagtatakda kung gaano ito kalinaw. | Color, Clip Low, Clip High |
| **Matte Choker** ✱ | artwork | Pinapaliit ang sakop ng matte. Palambutin ang gilid gamit ang Feather. | Choke, Feather, Invert |
| **Matte Fringe** ✱ | artwork | Hinahalo ang kulay ng background sa panloob na gilid ng matte. | Edge Size, Feather, Color |
| **Radial Wipe** ✱ | artwork | Paikot na itinatago ang isang hiwa ng layer mula sa Start Angle. | Progress, Start Angle, Center |
| **Solid Matte** ✱ | artwork | Pinupuno ng iisang kulay ang mga bahaging transparent. | Color, Alpha, Punch Out |
| **Vignette** ✱ | artwork | Pinadidilim ang mga gilid sa paligid ng napiling bilog o oval. | Size, Roundness, Feather |
| **Wipe** ✱ | artwork | Itinatago ang magkabilang gilid. I-animate ang Start o End para unti-unting ilabas ang layer. | Start, End, Angle |

[↑ Balik sa listahan](directory.md)

## Keying

Sa Matte/Mask/Key, tingnan ang gilid ng subject habang nagbabago ang key color.

| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **Crop** ✱ | artwork | Pumuputol mula sa kaliwa, itaas, kanan o ibaba. | Left, Top, Right |
| **Difference Matte** ✱ | artwork | Itinatago ang mga bahaging kapareho ng larawan sa likod. | Threshold, Feather |

[↑ Balik sa listahan](directory.md)

## Opacity

Maglagay ng photo sa ilalim para makita ang pagbabago sa visibility.


| [Desktop ↗](../images/desktop/category-opacity.webp) | [Mobile ↗](../images/mobile/category-opacity.webp) |
| :---: | :---: |
| [<img src="../images/desktop/category-opacity.webp" width="640" alt="desktop · Mga pagpipilian sa Opacity sa Effect Browser">](../images/desktop/category-opacity.webp) | [<img src="../images/mobile/category-opacity.webp" width="188" alt="mobile layout · Mga pagpipilian sa Opacity sa Effect Browser">](../images/mobile/category-opacity.webp) |

*Mga pagpipilian sa Opacity sa Effect Browser.*


| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **Blink** ✱ | artwork | Paulit-ulit na ipinakikita at itinatago ang layer sa itinakdang dalas. | Frequency |
| **Block Dissolve** ✱ | artwork | Inaalis nang sapalaran ang mga kahon sa grid. I-animate ang Strength para unti-unting mawala. | Strength, Size, Stretch |
| **Dissolve** ✱ | artwork | Inaalis nang pakalat-kalat ang mga pixel o bloke. | Strength, Seed |
| **Fade In/Out** | artwork | Dahan-dahang inilalabas ang layer sa simula at itinatago sa dulo. | In, Out, Style |
| **Feather** ✱ | artwork | Pinapalambot ang hangganan ng transparency habang nananatili ang kulay sa loob. | Strength, Iterations |
| **Flicker** ✱ | artwork | Pabago-bago ang linaw ng layer na parang ilaw na pumipitik. | Frequency, Strength, Seed |
| **Pulse Opacity** ✱ | artwork | Paulit-ulit na pinapatingkad at pinapapusyaw ang layer sa regular na ritmo. | Frequency, Strength, Starting Phase |

[↑ Balik sa listahan](directory.md)

## Repeat

Magsimula sa kaunting kopya. Dagdagan lang kapag tama na ang pagitan.


| [Desktop ↗](../images/desktop/category-repeat.webp) | [Mobile ↗](../images/mobile/category-repeat.webp) |
| :---: | :---: |
| [<img src="../images/desktop/category-repeat.webp" width="640" alt="desktop · Mga pagpipilian sa Repeat sa Effect Browser">](../images/desktop/category-repeat.webp) | [<img src="../images/mobile/category-repeat.webp" width="188" alt="mobile layout · Mga pagpipilian sa Repeat sa Effect Browser">](../images/mobile/category-repeat.webp) |

*Mga pagpipilian sa Repeat sa Effect Browser.*


| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **Grid Repeat** ✱ | shape, text, image or video, 64 extra copies | Inaayos ang mga kopya sa mga hilera at hanay. | Count, Position, Stagger |
| **Linear Repeat** ✱ | shape, text, image or video, 64 extra copies | Inilalagay ang mga kopya sa isang tuwid na linya. | Count, Position, Range Position |
| **Radial Repeat** ✱ | shape, text, image or video, 64 extra copies | Inilalagay ang mga kopya sa paligid ng isang sentro. | Count, Radius, Orientation |
| **Repeat** ✱ | shape, text, image or video, up to 9999 copies | Nagdaragdag ng mga kopyang puwedeng baguhin ang puwesto at oras ng galaw. | Count, Time, Offset |
| **Repeat Along Path** ✱ | shape, text, image or video, up to 150 copies with a visual guide directly below | Inilalatag ang mga kopya sa tabas ng gabay na layer. | Count, Start, End |
| **Scatter Field** ✱ | shape, text, image or video, 64 extra copies | Ikinakalat ang mga kopya sa kalawakang 3D. | Position, Position Z, Density |
| **Scatter Repeat** ✱ | shape, text, image or video, 64 extra copies | Ikinakalat ang mga kopya sa loob ng isang bilog. | Count, Radius, Evolution |
| **Tile** ✱ | artwork | Inuulit ang larawan sa mga kahon ng grid. | Scale, Offset, Mirror |
| **Video Feedback** ✱ | artwork | Nagpapatong ng magkakasunod na kopya sa loob ng kasalukuyang frame. | Copies, Zoom, Rotation |

[↑ Balik sa listahan](directory.md)

## Text

Gumamit ng maikling salita bago subukan sa talata.


| [Desktop ↗](../images/desktop/category-text.webp) | [Mobile ↗](../images/mobile/category-text.webp) |
| :---: | :---: |
| [<img src="../images/desktop/category-text.webp" width="640" alt="desktop · Mga pagpipilian sa Text sa Effect Browser">](../images/desktop/category-text.webp) | [<img src="../images/mobile/category-text.webp" width="188" alt="mobile layout · Mga pagpipilian sa Text sa Effect Browser">](../images/mobile/category-text.webp) |

*Mga pagpipilian sa Text sa Effect Browser.*


| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **Count Up/Down** ✱ | text | Binabago ang mga numero sa text para magbilang pataas o pababa. | Add, Multiply |
| **Font Weight** ✱ | text with a variable wght axis | Binabago ang kapal ng letra sa Lora Variable o ibang font na may weight axis. | Weight |
| **Text Along Path** ✱ | text | Inilalatag ang teksto sa arko, bilog o tabas ng layer sa ilalim nito. | Path, Position, Align |
| **Text Blips** ✱ | text | Isa-isang inilalabas ang mga letra na may maikling tunog bawat isa. | Voice, Project audio name or ID, Volume<br>Subukan ang **Hero** |
| **Text Progress** ✱ | text | Piliin kung aling mga letra ang makikita. Puwede ring magpakita ng kumukurap na cursor. | Start, End, Cursor |
| **Text Randomizer** ✱ | text | Pinapalitan ang ilang letra sa napiling bahagi. I-animate ang Evolution para magpalit-palit ang mga ito. | Amount, Evolution, Seed |
| **Text Shake** ✱ | text | Hiwa-hiwalay na pinanginginig ang mga letra. | Style, Amount, Speed<br>Subukan ang **Nervous** |
| **Text Spacing** ✱ | text | Binabago ang pagitan ng mga letra at ang agwat ng mga linya. | Letter Spacing, Word Spacing, Line Spacing |
| **Text Transform** ✱ | text | Iginagalaw, iniikot, kinukulayan o binabago ang laki at linaw ng bawat letra, salita o linya. | Start, End, Phase<br>Subukan ang **Wave** |
| **Timecode** ✱ | text | Ginagawang tumatakbong orasan ng layer o project ang teksto. | Relative, Frames |

[↑ Balik sa listahan](directory.md)

## Other

Basahin ang kailangang layer bago mag-apply.


| [Desktop ↗](../images/desktop/category-other.webp) | [Mobile ↗](../images/mobile/category-other.webp) |
| :---: | :---: |
| [<img src="../images/desktop/category-other.webp" width="640" alt="desktop · Mga pagpipilian sa Other sa Effect Browser">](../images/desktop/category-other.webp) | [<img src="../images/mobile/category-other.webp" width="188" alt="mobile layout · Mga pagpipilian sa Other sa Effect Browser">](../images/mobile/category-other.webp) |

*Mga pagpipilian sa Other sa Effect Browser.*


| Effect | Layer | Gamit | Subukan |
| --- | --- | --- | --- |
| **Channel Remap (HSV)** ✱ | artwork | Binubuo ang kulay, tindi, liwanag at transparency mula sa iba pang channel. | H, S, V |
| **Channel Remap (RGB)** ✱ | artwork | Pinagpapalit o pinapalitan ang pinagmulan ng bawat channel ng kulay. | R, G, B |
| **Copy Background** ✱ | artwork | Kinokopya ang nasa likod sa loob ng hugis. Ihalo ang sariling kulay nito gamit ang Fill. | Fill |
| **Echo Keyframes** ✱ | shape, text, image or video, up to 20 copies | Nag-iiwan ng mga kopya ng mga naunang puwesto habang gumagalaw ang layer. | Seconds, Count, Alpha |
| **Fill Behind** ✱ | artwork | Pinupuno ang likod ng frame ng pinalaki at pinalabong kopya ng larawan. | Strength, Feather, Saturation |
| **Magnify Background** ✱ | artwork | Ginagawang lente ang hugis para palakihin ang bahagi ng background sa ilalim nito. | Scale, Magnify Layer, Sampling |
| **Parenting Helper** ✱ | artwork or null controller | Pinipili kung paano susunod ang laki at pag-ikot ng anak sa parent layer. | Scale, Rotation, Scale Weight |
| **Time Quantization** ✱ | artwork | Binabawasan ang dalas ng pagbabago ng layer para magmukhang stop motion ang galaw. | Steps/sec |

[↑ Balik sa listahan](directory.md)

---

[← Effects at presets](effects.md)　 ·　 [Home](README.md)　 ·　 [3D Studio →](studio.md)
