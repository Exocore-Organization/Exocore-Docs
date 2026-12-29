**English** · [Tagalog](tl/preview.md)

<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Guide](README.md#guide)　 /　 [Screenshots](gallery.md)

# Preview and performance

## Smooth out playback

Start with **Auto**. If playback stutters, switch to **¼** and replay the same section. Pause and switch to **Full** to inspect a text edge or mask.

| [Desktop ↗](images/desktop/rail.webp) | [Mobile ↗](images/mobile/rail.webp) |
| :---: | :---: |
| [<img src="images/desktop/rail.webp" width="640" alt="Desktop · On desktop, look on the left. On mobile, tap the icon to the right of the playback controls to open the preview tools.">](images/desktop/rail.webp) | [<img src="images/mobile/rail.webp" width="188" alt="Mobile · On desktop, look on the left. On mobile, tap the icon to the right of the playback controls to open the preview tools.">](images/mobile/rail.webp) |

*On desktop, look on the left. On mobile, tap the icon to the right of the playback controls to open the preview tools.*

Use the grid to align edges. Use the preview **+ / −** to zoom the view. Pinching on the canvas can resize the selected artwork.

| [Desktop ↗](images/desktop/quality.webp) | [Mobile ↗](images/mobile/quality.webp) |
| :---: | :---: |
| [<img src="images/desktop/quality.webp" width="640" alt="Desktop · Below Null, tap Auto or the current quality to see sizes for your project.">](images/desktop/quality.webp) | [<img src="images/mobile/quality.webp" width="188" alt="Mobile · Below Null, tap Auto or the current quality to see sizes for your project.">](images/mobile/quality.webp) |

*Below Null, tap Auto or the current quality to see sizes for your project.*

| Mode | Example for 1920 × 1080 | When to use it |
| --- | --- | --- |
| Auto | Changes as you work | Everyday playback |
| Full | 1920 × 1080 | Inspect fine detail |
| ½ | 960 × 540 | Adjust placement and color |
| ¼ | 480 × 270 | Work with many layers, video or blur |

At quarter width and height, resolution-dependent operations process one sixteenth of the original pixels. Interface text and simple shapes may still look sharp. Export resolution stays the same. **Low Quality Preview** in Home settings selects ¼. Turn it off to return to Auto.

## Set 3D quality separately

| [Desktop ↗](images/desktop/quality-3d.webp) | [Mobile ↗](images/mobile/quality-3d.webp) |
| :---: | :---: |
| [<img src="images/desktop/quality-3d.webp" width="640" alt="Desktop · Open 3D · Auto at the top of Studio or change it in 3D Rotation.">](images/desktop/quality-3d.webp) | [<img src="images/mobile/quality-3d.webp" width="188" alt="Mobile · Open 3D · Auto at the top of Studio or change it in 3D Rotation.">](images/mobile/quality-3d.webp) |

*Open 3D · Auto at the top of Studio or change it in 3D Rotation.*

For a 720 × 720 scene preview, half is 360 × 360 and quarter is 180 × 180. Try ¼ while orbiting a large world. Full is capped at 720 per side in Studio and 768 for the model preview on the timeline. Memory pressure can reduce these values.

## Check the cache and memory

**Green** on the ruler shows frames ready for playback. **Blue** shows frames still pending. Editing or changing the view can clear the green area. Replay a few seconds before adding another effect.

| [Desktop ↗](images/desktop/dark-home.webp) | [Mobile ↗](images/mobile/dark-home.webp) |
| :---: | :---: |
| [<img src="images/desktop/dark-home.webp" width="640" alt="Desktop · Open Settings from the Home menu or the desktop sidebar.">](images/desktop/dark-home.webp) | [<img src="images/mobile/dark-home.webp" width="188" alt="Mobile · Open Settings from the Home menu or the desktop sidebar.">](images/mobile/dark-home.webp) |

*Open Settings from the Home menu or the desktop sidebar.*

| [Desktop ↗](images/desktop/settings.webp) | [Mobile ↗](images/mobile/settings.webp) |
| :---: | :---: |
| [<img src="images/desktop/settings.webp" width="640" alt="Desktop · Check Playback stats and Preview RAM budget before adjusting memory.">](images/desktop/settings.webp) | [<img src="images/mobile/settings.webp" width="188" alt="Mobile · Check Playback stats and Preview RAM budget before adjusting memory.">](images/mobile/settings.webp) |

*Check Playback stats and Preview RAM budget before adjusting memory.*

- **Now** shows current use. **Peak** shows the highest recorded use. The budget covers previews and caches. Leave space for media, the interface and other apps.
- Keep **Auto** if unsure. To shrink the cache, lower the budget or choose **Custom limit** and enter MiB within the displayed range. Replay the same shot to compare.
- **Reduce Home motion** limits Home animations. In **Appearance**, pick Light, Dark or System.
- **Default Layer Duration** sets the length of new layers. **Audio Resampling** affects sound when changing sample rates. Try High and listen to the result.

If only one shot slows down, temporarily hide a heavy layer or disable one effect. Try a shorter clip or smaller source if playback improves. Restore the layers and effects you want before exporting.

---

← [3D animation and camera](flight.md)　 ·　 [Home](README.md)　 ·　 [Export and backup](export.md) →
