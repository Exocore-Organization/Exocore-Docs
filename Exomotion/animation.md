**English** · [Tagalog](tl/animation.md)

<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Guide](README.md#guide)　 /　 [Screenshots](gallery.md)

# Motion and keyframes

## Make your first two keyframes

A keyframe records a value at one point in time. Use a new circle to practice without changing existing animation.

1. Select the circle and open **Move & Transform**. At the start of the layer, swipe the pad to place the circle on the left.
2. Tap **◇** to record the position. Advance to frame 15.
3. Swipe right. Once a property has a key, changing it at another time adds a key there. Check for a diamond before tapping again.
4. Play the clip. If the circle jumps, check that the keys are on separate frames and that **Hold** is off.

| [Desktop ↗](images/desktop/transform.webp) | [Mobile ↗](images/mobile/transform.webp) |
| :---: | :---: |
| [<img src="images/desktop/transform.webp" width="640" alt="Desktop · A bright diamond belongs to the active property. Faint diamonds can belong to other properties.">](images/desktop/transform.webp) | [<img src="images/mobile/transform.webp" width="188" alt="Mobile · A bright diamond belongs to the active property. Faint diamonds can belong to other properties.">](images/mobile/transform.webp) |

*A bright diamond belongs to the active property. Faint diamonds can belong to other properties.*

## Rotate, resize and skew

| [Desktop ↗](images/desktop/rotation.webp) | [Mobile ↗](images/mobile/rotation.webp) |
| :---: | :---: |
| [<img src="images/desktop/rotation.webp" width="640" alt="Desktop · Start at 0° and turn the dial to 30° on the next key. Tap a number to type a precise angle.">](images/desktop/rotation.webp) | [<img src="images/mobile/rotation.webp" width="188" alt="Mobile · Start at 0° and turn the dial to 30° on the next key. Tap a number to type a precise angle.">](images/mobile/rotation.webp) |

*Start at 0° and turn the dial to 30° on the next key. Tap a number to type a precise angle.*

Open **3D Rotation**. **Tilt X** nods, **Turn Y** looks sideways and **Roll Z** rotates in the plane of the screen. At 90° a flat title can disappear edge-on. **Lens** controls framing. At −100% the width is half what it is at 0%.

| [Desktop ↗](images/desktop/turn.webp) | [Mobile ↗](images/mobile/turn.webp) |
| :---: | :---: |
| [<img src="images/desktop/turn.webp" width="640" alt="Desktop · Set Turn Y to −65° at the first key and return to 0° after 15 frames.">](images/desktop/turn.webp) | [<img src="images/mobile/turn.webp" width="188" alt="Mobile · Set Turn Y to −65° at the first key and return to 0° after 15 frames.">](images/mobile/turn.webp) |

*Set Turn Y to −65° at the first key and return to 0° after 15 frames.*

For a staggered entrance, use a separate text layer per letter. Offset each by three frames.

| [Desktop ↗](images/desktop/size.webp) | [Mobile ↗](images/mobile/size.webp) |
| :---: | :---: |
| [<img src="images/desktop/size.webp" width="640" alt="Desktop · Drag the ruler or enter a size. For a bounce, grow slightly past the target and settle four frames later.">](images/desktop/size.webp) | [<img src="images/mobile/size.webp" width="188" alt="Mobile · Drag the ruler or enter a size. For a bounce, grow slightly past the target and settle four frames later.">](images/mobile/size.webp) |

*Drag the ruler or enter a size. For a bounce, grow slightly past the target and settle four frames later.*

| [Desktop ↗](images/desktop/skew.webp) | [Mobile ↗](images/mobile/skew.webp) |
| :---: | :---: |
| [<img src="images/desktop/skew.webp" width="640" alt="Desktop · Lean a moving title slightly, then return Skew to zero so the words are easy to read.">](images/desktop/skew.webp) | [<img src="images/mobile/skew.webp" width="188" alt="Mobile · Lean a moving title slightly, then return Skew to zero so the words are easy to read.">](images/mobile/skew.webp) |

*Lean a moving title slightly, then return Skew to zero so the words are easy to read.*

## Shape the timing

Place the playhead **between two keys** and tap the curve icon. Use **⋯ → Transform track** to choose the property. Time runs from left to right. A steep slope means faster change.

| [Desktop ↗](images/desktop/curve.webp) | [Mobile ↗](images/mobile/curve.webp) |
| :---: | :---: |
| [<img src="images/desktop/curve.webp" width="640" alt="Desktop · The rightmost column changes curve type. The next column selects presets.">](images/desktop/curve.webp) | [<img src="images/mobile/curve.webp" width="188" alt="Mobile · The rightmost column changes curve type. The next column selects presets.">](images/mobile/curve.webp) |

*The rightmost column changes curve type. The next column selects presets.*

| [Desktop ↗](images/desktop/bounce.webp) | [Mobile ↗](images/mobile/bounce.webp) |
| :---: | :---: |
| [<img src="images/desktop/bounce.webp" width="640" alt="Desktop · Drag the yellow handle horizontally to change timing and vertically to change intensity.">](images/desktop/bounce.webp) | [<img src="images/mobile/bounce.webp" width="188" alt="Mobile · Drag the yellow handle horizontally to change timing and vertically to change intensity.">](images/mobile/bounce.webp) |

*Drag the yellow handle horizontally to change timing and vertically to change intensity.*

| [Desktop ↗](images/desktop/steps.webp) | [Mobile ↗](images/mobile/steps.webp) |
| :---: | :---: |
| [<img src="images/desktop/steps.webp" width="640" alt="Desktop · Drag horizontally for the number of steps and upward for softer transitions.">](images/desktop/steps.webp) | [<img src="images/mobile/steps.webp" width="188" alt="Mobile · Drag horizontally for the number of steps and upward for softer transitions.">](images/mobile/steps.webp) |

*Drag horizontally for the number of steps and upward for softer transitions.*

Use the opposing arrows to reverse easing. In **⋯**, choose **Copy Curve**, select another interval and **Paste Curve**. Use **Paste to all segments** only when each interval should have the same timing.

A blank graph means you should check the selected property and move between two of its keys. Changing a value on a key updates that key. Tap its diamond to remove it. Without keys, a property holds one value for the whole layer.

## Move several keys together

| [Desktop ↗](images/desktop/edit-keys.webp) | [Mobile ↗](images/mobile/edit-keys.webp) |
| :---: | :---: |
| [<img src="images/desktop/edit-keys.webp" width="640" alt="Desktop · Open More → Edit Keyframes and select a property or All.">](images/desktop/edit-keys.webp) | [<img src="images/mobile/edit-keys.webp" width="188" alt="Mobile · Open More → Edit Keyframes and select a property or All.">](images/mobile/edit-keys.webp) |

*Open More → Edit Keyframes and select a property or All.*

Tap frame numbers and use **Drag to shift** or **−1f / +1f**. To repeat a movement, move to a free frame and choose **Duplicate here**. Make sure the last key fits inside the layer, then choose **Done**.

---

← [Layers and timeline](timeline.md)　 ·　 [Home](README.md)　 ·　 [Nulls and cameras](null.md) →
