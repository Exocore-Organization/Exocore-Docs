**English** · [Tagalog](tl/studio.md)

<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Guide](README.md#guide)　 /　 [Screenshots](gallery.md)

# 3D Studio

To tilt an existing title, open [3D Rotation](animation.md). To arrange objects in space and move a camera between them, use **3D Studio**.

| [Desktop ↗](images/desktop/add-3d.webp) | [Mobile ↗](images/mobile/add-3d.webp) |
| :---: | :---: |
| [<img src="images/desktop/add-3d.webp" width="640" alt="Desktop · In the editor, open + and choose 3D.">](images/desktop/add-3d.webp) | [<img src="images/mobile/add-3d.webp" width="188" alt="Mobile · In the editor, open + and choose 3D.">](images/mobile/add-3d.webp) |

*In the editor, open + and choose 3D.*

Choose **3D Scene** for an empty space, **3D Character** for a figure you can pose, **3D Text** for lettering or **Media in 3D** for a photo or clip. Use **Import model** for an existing file.

| [Desktop ↗](images/desktop/empty-scene.webp) | [Mobile ↗](images/mobile/empty-scene.webp) |
| :---: | :---: |
| [<img src="images/desktop/empty-scene.webp" width="640" alt="Desktop · In a blank scene, tap + Add for your first object.">](images/desktop/empty-scene.webp) | [<img src="images/mobile/empty-scene.webp" width="188" alt="Mobile · In a blank scene, tap + Add for your first object.">](images/mobile/empty-scene.webp) |

*In a blank scene, tap + Add for your first object.*

| [Desktop ↗](images/desktop/studio-add.webp) | [Mobile ↗](images/mobile/studio-add.webp) |
| :---: | :---: |
| [<img src="images/desktop/studio-add.webp" width="640" alt="Desktop · Each new object joins the current scene.">](images/desktop/studio-add.webp) | [<img src="images/mobile/studio-add.webp" width="188" alt="Mobile · Each new object joins the current scene.">](images/mobile/studio-add.webp) |

*Each new object joins the current scene.*

## Find and change a part

Drag empty space to orbit. Choose **Focus** on a selected part. On mobile, pinch to zoom and pan with two fingers. Tap the percentage to reset framing. Use **Grid** for alignment or **X-ray** to see overlaps. Orbiting is independent of the [camera used for rendering](flight.md).

| [Desktop ↗](images/desktop/studio.webp) | [Mobile ↗](images/mobile/studio.webp) |
| :---: | :---: |
| [<img src="images/desktop/studio.webp" width="640" alt="Desktop · Select a part from Scene collection on desktop or tap its name below the mobile preview.">](images/desktop/studio.webp) | [<img src="images/mobile/studio.webp" width="188" alt="Mobile · Select a part from Scene collection on desktop or tap its name below the mobile preview.">](images/mobile/studio.webp) |

*Select a part from Scene collection on desktop or tap its name below the mobile preview.*

Choose **Move**, **Rotate**, **Scale**, **Color** or **Light**. On mobile, tap the tool name to switch. Collapse the values with the arrow beside the three dots for more timeline space.

## Turn an outline into a model

Choose **+ Add → Shapes & Draw**. Start with a Triangle, Cylinder, Hexagon or Star. To draw your own shape, trace an outline or tap each corner. Avoid crossing the line. Use **Undo point** to correct a corner or **Clear** to start over.

| [Desktop ↗](images/desktop/extrude.webp) | [Mobile ↗](images/mobile/extrude.webp) |
| :---: | :---: |
| [<img src="images/desktop/extrude.webp" width="640" alt="Desktop · Tap the corners of an arrow. The outline closes automatically.">](images/desktop/extrude.webp) | [<img src="images/mobile/extrude.webp" width="188" alt="Mobile · Tap the corners of an arrow. The outline closes automatically.">](images/mobile/extrude.webp) |

*Tap the corners of an arrow. The outline closes automatically.*

Set **Depth**, choose **Extrude** and orbit to check the thickness. Set **Color** and adjust **Light** until the edges are easy to see.

## Make a 3D title

| [Desktop ↗](images/desktop/text-3d.webp) | [Mobile ↗](images/mobile/text-3d.webp) |
| :---: | :---: |
| [<img src="images/desktop/text-3d.webp" width="640" alt="Desktop · Choose + Add → 3D Text and adjust the word and depth before splitting it.">](images/desktop/text-3d.webp) | [<img src="images/mobile/text-3d.webp" width="188" alt="Mobile · Choose + Add → 3D Text and adjust the word and depth before splitting it.">](images/mobile/text-3d.webp) |

*Choose + Add → 3D Text and adjust the word and depth before splitting it.*

| [Desktop ↗](images/desktop/fonts.webp) | [Mobile ↗](images/mobile/fonts.webp) |
| :---: | :---: |
| [<img src="images/desktop/fonts.webp" width="640" alt="Desktop · Select the text object and open Tools → 3D Fonts.">](images/desktop/fonts.webp) | [<img src="images/mobile/fonts.webp" width="188" alt="Mobile · Select the text object and open Tools → 3D Fonts.">](images/mobile/fonts.webp) |

*Select the text object and open Tools → 3D Fonts.*

Pick a built-in font or **Import TTF / OTF**. Check the spelling and all characters. Keep the word together to move it as one. For individual entrances choose **Split letters**.

Try **TALA**. On T, [key Y rotation](flight.md) at −70° on frame 0 and 0° on frame 12. Start the same motion on the other letters at frames 4, 8 and 12.

## Place media in a scene

At the desired frame, choose **+ Add → Media**. Pick a PNG, JPEG, WebP, BMP, GIF or MP4. It stays flat. Move it in front of or behind a model. If you see a thin line, rotate it toward the camera.

- GIFs loop. Short videos hold their final frame. Extend the scene layer on the main timeline for a longer shot.
- MP4 playback inside Studio is silent. Add [audio](media.md) on the main timeline. The Project ZIP includes original media, so review it before sharing.
- Allow up to eight media objects per scene and eight visible across all scenes. Keep each file within 20 MiB and the scene’s total near or below 24 MiB.

## Import an existing model

Choose **Import model** and select related files together. Check the part count and colors before choosing **Done**.

| Format | What to prepare |
| --- | --- |
| GLB | A single file with geometry. Try this first. |
| glTF | On Android, select the companion .bin as well. |
| OBJ | Include the matching .mtl when available. |
| FBX | A copy with mesh geometry. |
| BLEND | A trusted file with modifiers applied and faces triangulated. If needed, export a GLB in Blender. |
| RBXL / RBXLX | A place with visible parts in Workspace. |
| RBXM / RBXMX | A Roblox model with local OBJ or GLB files for MeshParts. |

In **3D Studio → Import model**, GLB and glTF files using KHR_materials_pbrSpecularGlossiness now keep their diffuse color. Textures and gloss do not transfer. If you see a size warning, check that you opened the model picker. Include the BIN for glTF or the MTL for OBJ in the same selection.

For OBJ, FBX, BLEND and glTF, stay within **16 MiB** and **20,000 triangles**. The built-in Blender reader allows 32 MiB after decompression. Expect geometry and basic colors. Original textures, rigs, animation and cameras may be missing. A single mesh produces one track. Separate the arms first to animate them independently.

For a MeshPart named Roof, select Roof.obj or Roof.glb too. A ZIP should contain exactly one Roblox place or model. Valid .rblx files also work. Worlds with more than 256 visible parts may combine objects on one track. Check which parts highlight together before deleting. Scripts do not run in the edit.

## Style the whole scene

| [Desktop ↗](images/desktop/studio-tools.webp) | [Mobile ↗](images/mobile/studio-tools.webp) |
| :---: | :---: |
| [<img src="images/desktop/studio-tools.webp" width="640" alt="Desktop · Tools separates individual object controls from Scene Layer controls.">](images/desktop/studio-tools.webp) | [<img src="images/mobile/studio-tools.webp" width="188" alt="Mobile · Tools separates individual object controls from Scene Layer controls.">](images/mobile/studio-tools.webp) |

*Tools separates individual object controls from Scene Layer controls.*

**Tools → Effects**, **Blending & Opacity** and **Color & Fill** affect the entire 3D layer. For one arm, select that part and use **Color**. Scrub the time slider to check other frames.

| [Desktop ↗](images/desktop/fx-3d.webp) | [Mobile ↗](images/mobile/fx-3d.webp) |
| :---: | :---: |
| [<img src="images/desktop/fx-3d.webp" width="640" alt="Desktop · Choose Back to 3D to continue posing with your changes in the draft.">](images/desktop/fx-3d.webp) | [<img src="images/mobile/fx-3d.webp" width="188" alt="Mobile · Choose Back to 3D to continue posing with your changes in the draft.">](images/mobile/fx-3d.webp) |

*Choose Back to 3D to continue posing with your changes in the draft.*

## Save a model and finish

| [Desktop ↗](images/desktop/models.webp) | [Mobile ↗](images/mobile/models.webp) |
| :---: | :---: |
| [<img src="images/desktop/models.webp" width="640" alt="Desktop · My Models separates Built-in starting points from Saved copies.">](images/desktop/models.webp) | [<img src="images/mobile/models.webp" width="188" alt="Mobile · My Models separates Built-in starting points from Saved copies.">](images/mobile/models.webp) |

*My Models separates Built-in starting points from Saved copies.*

| [Desktop ↗](images/desktop/save-model.webp) | [Mobile ↗](images/mobile/save-model.webp) |
| :---: | :---: |
| [<img src="images/desktop/save-model.webp" width="640" alt="Desktop · Choose the entire scene, a selected group or one part with its children.">](images/desktop/save-model.webp) | [<img src="images/mobile/save-model.webp" width="188" alt="Mobile · Choose the entire scene, a selected group or one part with its children.">](images/mobile/save-model.webp) |

*Choose the entire scene, a selected group or one part with its children.*

Open **+ Add → My Models → Save**. Name the copy. Choose **Save to My Models** for this device or **Save file** for a portable .exomodel up to 64 MiB. This keeps geometry and object animation. For camera, audio, markers and effects, export a [Project ZIP](export.md).

Use **Undo** and **Redo** for small corrections. **Done** sends the draft to the main timeline. **Cancel** discards unconfirmed changes.

| [Desktop ↗](images/desktop/return-3d.webp) | [Mobile ↗](images/mobile/return-3d.webp) |
| :---: | :---: |
| [<img src="images/desktop/return-3d.webp" width="640" alt="Desktop · Select the model layer and choose Edit 3D scene to return to its parts.">](images/desktop/return-3d.webp) | [<img src="images/mobile/return-3d.webp" width="188" alt="Mobile · Select the model layer and choose Edit 3D scene to return to its parts.">](images/mobile/return-3d.webp) |

*Select the model layer and choose Edit 3D scene to return to its parts.*

Select an object and choose **Delete**. For several, hold one track and check the others before tapping trash. After deleting the last object you can still add another or undo. **Delete scene layer** removes the main timeline layer. Deleting a group removes its contents too. Use **Ungroup** to keep the parts.

---

← [Effect directory](directory.md)　 ·　 [Home](README.md)　 ·　 [3D animation and camera](flight.md) →
