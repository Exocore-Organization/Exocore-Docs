**English** · [Tagalog](tl/null.md)

<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Guide](README.md#guide)　 /　 [Screenshots](gallery.md)

# Nulls and cameras

Use a **Null** to move several layers together while each keeps its own animation. A **Camera** changes what you see in the shot. To collapse several rows into one, use a [group](timeline.md).

## Link layers to a Null

| [Desktop ↗](images/desktop/add-object.webp) | [Mobile ↗](images/mobile/add-object.webp) |
| :---: | :---: |
| [<img src="images/desktop/add-object.webp" width="640" alt="Desktop · Start with two shapes. Select both and choose the linked circles → + New Null parent.">](images/desktop/add-object.webp) | [<img src="images/mobile/add-object.webp" width="188" alt="Mobile · Start with two shapes. Select both and choose the linked circles → + New Null parent.">](images/mobile/add-object.webp) |

*Start with two shapes. Select both and choose the linked circles → + New Null parent.*

On an existing Null, open **Link layers** and check each layer that should follow it. On a child, open **Parent layer** to check the connection. Choose **None** to disconnect it.

| [Desktop ↗](images/desktop/null.webp) | [Mobile ↗](images/mobile/null.webp) |
| :---: | :---: |
| [<img src="images/desktop/null.webp" width="640" alt="Desktop · Select the Null and key its position. Advance 20 frames and move it right.">](images/desktop/null.webp) | [<img src="images/mobile/null.webp" width="188" alt="Mobile · Select the Null and key its position. Advance 20 frames and move it right.">](images/mobile/null.webp) |

*Select the Null and key its position. Advance 20 frames and move it right.*

Both shapes should move. In **Z**, swipe up to move farther away and down to come closer. Return to X or Y for movement across the canvas.

## Check the result

In Tala, select **Sistema** or one of its three children. Tap **Null ▶** in the preview tools. Choose **Select linked layers** to see which layers follow Sistema.

| [Desktop ↗](images/desktop/solo.webp) | [Mobile ↗](images/mobile/solo.webp) |
| :---: | :---: |
| [<img src="images/desktop/solo.webp" width="640" alt="Desktop · Hold Before on a moving frame, release it and choose Replay.">](images/desktop/solo.webp) | [<img src="images/mobile/solo.webp" width="188" alt="Mobile · Hold Before on a moving frame, release it and choose Replay.">](images/mobile/solo.webp) |

*Hold Before on a moving frame, release it and choose Replay.*

With two distinct transform key times, Replay starts at the first key. Exit with **Null ▶**, Escape or Back. Solo changes the preview only. Other visible layers remain in your export.

## Track a subject with a camera

| [Desktop ↗](images/desktop/object-camera.webp) | [Mobile ↗](images/mobile/object-camera.webp) |
| :---: | :---: |
| [<img src="images/desktop/object-camera.webp" width="640" alt="Desktop · Choose + → Object → Camera and enable Active Camera View in the preview tools.">](images/desktop/object-camera.webp) | [<img src="images/mobile/object-camera.webp" width="188" alt="Mobile · Choose + → Object → Camera and enable Active Camera View in the preview tools.">](images/mobile/object-camera.webp) |

*Choose + → Object → Camera and enable Active Camera View in the preview tools.*

Key the camera in **Move & Transform** on the first frame. Advance to another frame and reframe your subject. Play in camera view.

Try a smaller **FOV** for tighter framing. For focus blur, set the focus distance close to the subject’s distance. Link the camera to its own Null to control tracking separately from rotation. For travel inside a 3D scene, try [Fly](flight.md).

---

← [Motion and keyframes](animation.md)　 ·　 [Home](README.md)　 ·　 [Effects and presets](effects.md) →
