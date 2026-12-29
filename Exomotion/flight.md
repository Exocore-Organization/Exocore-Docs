**English** · [Tagalog](tl/flight.md)

<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Guide](README.md#guide)　 /　 [Screenshots](gallery.md)

# 3D animation and camera

Watch [Kaway](assets/Kaway.mp4) and import [Kaway.zip](assets/Kaway.zip). The figure waves in the first second. Use the second to try another wave. The sample opens at frame 12, so rewind before playing.

## Animate one arm

1. Start with **+ → 3D → 3D Character** or open **Character 1 → Edit 3D scene** in Kaway.
2. Select **Arm L → Rotate**. At frame 0, set Z to 0°. Tap the diamond if there is no key.
3. At frame 12, choose Z, tap **Type**, enter **90** and **Apply**. At frame 24, enter **0**. After the first key, changing a transform at another frame adds a key.
4. Play. Only the arm should rise. If the entire figure turns, undo and check whether you selected Body.

| [Desktop ↗](images/desktop/numeric.webp) | [Mobile ↗](images/mobile/numeric.webp) |
| :---: | :---: |
| [<img src="images/desktop/numeric.webp" width="640" alt="Desktop · Tap the highlighted number again or choose Type for an exact angle.">](images/desktop/numeric.webp) | [<img src="images/mobile/numeric.webp" width="188" alt="Mobile · Tap the highlighted number again or choose Type for an exact angle.">](images/mobile/numeric.webp) |

*Tap the highlighted number again or choose Type for an exact angle.*

Use **− / +** beside the pad for small changes. One tap adjusts Rotate by 1°, Move by 0.001 or Scale by 0.01. In Move, choose **XY** to move in two directions or tap one axis to lock the other two.

| [Desktop ↗](images/desktop/pose.webp) | [Mobile ↗](images/mobile/pose.webp) |
| :---: | :---: |
| [<img src="images/desktop/pose.webp" width="640" alt="Desktop · At frame 12, Arm L is horizontal. Look for three diamonds on its track.">](images/desktop/pose.webp) | [<img src="images/mobile/pose.webp" width="188" alt="Mobile · At frame 12, Arm L is horizontal. Look for three diamonds on its track.">](images/mobile/pose.webp) |

*At frame 12, Arm L is horizontal. Look for three diamonds on its track.*

## Time a pose to a beat

The 3D timeline starts at zero for this clip. Tap a name to select without seeking. Drag the ruler to scrub or drag the timecode for individual frames. Pinch the timeline or use the ruler’s **− / +** to zoom.

- Tap the time or bookmark to toggle a marker. Arrows jump between beats when available and step by frame otherwise.
- Swipe vertically for more parts. Open **All** for **Animated tracks**, **Selected track** or **Expand timeline**. Choose **Restore timeline** to go back.
- Drag a diamond to a free frame. On imported animation, blue lines show pose changes and purple shows camera changes. Only diamonds can be moved.

| [Desktop ↗](images/desktop/studio-graph.webp) | [Mobile ↗](images/mobile/studio-graph.webp) |
| :---: | :---: |
| [<img src="images/desktop/studio-graph.webp" width="640" alt="Desktop · Select the first key on Arm L and choose Graph. The S curve softens both ends of the lift.">](images/desktop/studio-graph.webp) | [<img src="images/mobile/studio-graph.webp" width="188" alt="Mobile · Select the first key on Arm L and choose Graph. The S curve softens both ends of the lift.">](images/mobile/studio-graph.webp) |

*Select the first key on Arm L and choose Graph. The S curve softens both ends of the lift.*

Drag the white handles or pick a preset. The curve runs from this key to the next. **⋯ → Hold** jumps straight to the next pose. Return to **Tracks** to edit the downward movement.

## Group parts

| [Desktop ↗](images/desktop/group-parts.webp) | [Mobile ↗](images/mobile/group-parts.webp) |
| :---: | :---: |
| [<img src="images/desktop/group-parts.webp" width="640" alt="Desktop · Hold Arm L for half a second and select Arm R too.">](images/desktop/group-parts.webp) | [<img src="images/mobile/group-parts.webp" width="188" alt="Mobile · Hold Arm L for half a second and select Arm R too.">](images/mobile/group-parts.webp) |

*Hold Arm L for half a second and select Arm R too.*

You can also choose **Tools → Select parts**. The parts must have the same parent. Choose **Group**. The camera stays separate.

| [Desktop ↗](images/desktop/group-3d.webp) | [Mobile ↗](images/mobile/group-3d.webp) |
| :---: | :---: |
| [<img src="images/desktop/group-3d.webp" width="640" alt="Desktop · Select the new group to reveal Edit Group next to Delete.">](images/desktop/group-3d.webp) | [<img src="images/mobile/group-3d.webp" width="188" alt="Mobile · Select the new group to reveal Edit Group next to Delete.">](images/mobile/group-3d.webp) |

*Select the new group to reveal Edit Group next to Delete.*

| [Desktop ↗](images/desktop/edit-group.webp) | [Mobile ↗](images/mobile/edit-group.webp) |
| :---: | :---: |
| [<img src="images/desktop/edit-group.webp" width="640" alt="Desktop · Inside Edit Group only the two arms are visible and editable.">](images/desktop/edit-group.webp) | [<img src="images/mobile/edit-group.webp" width="188" alt="Mobile · Inside Edit Group only the two arms are visible and editable.">](images/mobile/edit-group.webp) |

*Inside Edit Group only the two arms are visible and editable.*

Use **Back** for the full figure. In **Tools → Group settings**, rename the group, set its center of rotation or save a copy. **Ungroup** removes the group track and its motion. You can undo it.

## Link parts and position joints

| [Desktop ↗](images/desktop/link-parts.webp) | [Mobile ↗](images/mobile/link-parts.webp) |
| :---: | :---: |
| [<img src="images/desktop/link-parts.webp" width="640" alt="Desktop · Select Body and open Tools → Link parts. Checked parts are its direct children.">](images/desktop/link-parts.webp) | [<img src="images/mobile/link-parts.webp" width="188" alt="Mobile · Select Body and open Tools → Link parts. Checked parts are its direct children.">](images/mobile/link-parts.webp) |

*Select Body and open Tools → Link parts. Checked parts are its direct children.*

Link a visor to the head and the head to Body before posing. The visor should follow the head when it turns.

| [Desktop ↗](images/desktop/pivot.webp) | [Mobile ↗](images/mobile/pivot.webp) |
| :---: | :---: |
| [<img src="images/desktop/pivot.webp" width="640" alt="Desktop · Set the rotation pivot where the upper arm meets the shoulder.">](images/desktop/pivot.webp) | [<img src="images/mobile/pivot.webp" width="188" alt="Mobile · Set the rotation pivot where the upper arm meets the shoulder.">](images/mobile/pivot.webp) |

*Set the rotation pivot where the upper arm meets the shoulder.*

If the arm spins around its center, open **Rotation pivot** in More on mobile or **Rotate → Pivot** on desktop.

| [Desktop ↗](images/desktop/joints.webp) | [Mobile ↗](images/mobile/joints.webp) |
| :---: | :---: |
| [<img src="images/desktop/joints.webp" width="640" alt="Desktop · Enable Yellow joints and drag the yellow dot left or right.">](images/desktop/joints.webp) | [<img src="images/mobile/joints.webp" width="188" alt="Mobile · Enable Yellow joints and drag the yellow dot left or right.">](images/mobile/joints.webp) |

*Enable Yellow joints and drag the yellow dot left or right.*

The handle rotates a part on its local Z axis. Use Rotate for X and Y. To move the whole character, give **Body** two position keys. Each arm keeps its own motion.

## Frame the shot

| [Desktop ↗](images/desktop/camera.webp) | [Mobile ↗](images/mobile/camera.webp) |
| :---: | :---: |
| [<img src="images/desktop/camera.webp" width="640" alt="Desktop · Select Camera on the timeline. Camera View shows the shot.">](images/desktop/camera.webp) | [<img src="images/mobile/camera.webp" width="188" alt="Mobile · Select Camera on the timeline. Camera View shows the shot.">](images/mobile/camera.webp) |

*Select Camera on the timeline. Camera View shows the shot.*

In **Move**, drag the pad or tap the direction buttons. Key frame 0. At frame 24, tap **Right** four times. As the camera moves right, the subject moves left in the picture.

| [Desktop ↗](images/desktop/main-view.webp) | [Mobile ↗](images/mobile/main-view.webp) |
| :---: | :---: |
| [<img src="images/desktop/main-view.webp" width="640" alt="Desktop · In Main View the green outline shows camera coverage and the inset shows the shot.">](images/desktop/main-view.webp) | [<img src="images/mobile/main-view.webp" width="188" alt="Mobile · In Main View the green outline shows camera coverage and the inset shows the shot.">](images/mobile/main-view.webp) |

*In Main View the green outline shows camera coverage and the inset shows the shot.*

Orbit the overview to inspect the scene without changing the shot. Choose **Objects** to edit parts again.

| [Desktop ↗](images/desktop/aim.webp) | [Mobile ↗](images/mobile/aim.webp) |
| :---: | :---: |
| [<img src="images/desktop/aim.webp" width="640" alt="Desktop · In Aim, use Tilt X to look up or down and Turn Y to look sideways.">](images/desktop/aim.webp) | [<img src="images/mobile/aim.webp" width="188" alt="Mobile · In Aim, use Tilt X to look up or down and Turn Y to look sideways.">](images/mobile/aim.webp) |

*In Aim, use Tilt X to look up or down and Turn Y to look sideways.*

Use **Roll Z** for a tilted horizon and a negative **Lens** for a wider view. **Reset camera** resets the center, angle and lens at the current time.

| [Desktop ↗](images/desktop/ratio.webp) | [Mobile ↗](images/mobile/ratio.webp) |
| :---: | :---: |
| [<img src="images/desktop/ratio.webp" width="640" alt="Desktop · Open the aspect ratio beside Fly to check the project dimensions.">](images/desktop/ratio.webp) | [<img src="images/mobile/ratio.webp" width="188" alt="Mobile · Open the aspect ratio beside Fly to check the project dimensions.">](images/mobile/ratio.webp) |

*Open the aspect ratio beside Fly to check the project dimensions.*

Keep **Current project**, choose 16:9, 9:16, 4:5, 1:1 or 4:3, or enter even dimensions from 64 to 4096 and tap **Apply**. Confirming with **Done** changes the entire project. For smoother editing, lower [preview quality](preview.md) instead.

## Fly through a scene

| [Desktop ↗](images/desktop/fly.webp) | [Mobile ↗](images/mobile/fly.webp) |
| :---: | :---: |
| [<img src="images/desktop/fly.webp" width="640" alt="Desktop · Playback pauses in Fly. Explore the scene before choosing Set camera.">](images/desktop/fly.webp) | [<img src="images/mobile/fly.webp" width="188" alt="Mobile · Playback pauses in Fly. Explore the scene before choosing Set camera.">](images/mobile/fly.webp) |

*Playback pauses in Fly. Explore the scene before choosing Set camera.*

| Action | Desktop | Mobile |
| --- | --- | --- |
| Move forward, back or sideways | W, S, A, D | Hold the matching button |
| Rise or descend without tilting | Space or Shift | Up or Down |
| Look around | Drag the mouse or right-click to capture it. Escape releases it. | Swipe empty space with your other finger |
| Look straight down | Top | Top |

| [Desktop ↗](images/desktop/fly-controls.webp) | [Mobile ↗](images/mobile/fly-controls.webp) |
| :---: | :---: |
| [<img src="images/desktop/fly-controls.webp" width="640" alt="Desktop · Lower sensitivity for smaller turns. Adjust Fly speed to change travel speed.">](images/desktop/fly-controls.webp) | [<img src="images/mobile/fly-controls.webp" width="188" alt="Mobile · Lower sensitivity for smaller turns. Adjust Fly speed to change travel speed.">](images/mobile/fly-controls.webp) |

*Lower sensitivity for smaller turns. Adjust Fly speed to change travel speed.*

In **Controls**, try **Fine**, **Smooth** or **Fast**. Adjust button size, handedness and inverted vertical look if needed.

Choose **Set camera** at your first position. Add a camera key, advance the playhead, fly to the next position and set the camera again. Play from the start. Choose **Done** to return the scene and beat markers to the main timeline.

---

← [3D Studio](studio.md)　 ·　 [Home](README.md)　 ·　 [Preview and performance](preview.md) →
