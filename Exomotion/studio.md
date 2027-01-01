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

The current 3D Studio shares the original Exocore and Classic workspaces. Import a supported character as one editable group while retaining accessible individual parts/joints when offered by the model importer. Grouping does not convert a static model into a weighted skeletal rig. Enable Sky to choose a world-anchored procedural environment and adjust ambient tint; see [creative tools](creative-tools.md). For a valid edited existing Studio layer, leaving through the normal Back/Done path commits to that layer; invalid edits remain open for correction. The camera control applies the current validated pose when leaving Fly Camera. See [model compatibility](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.13/docs/model-import-compatibility.md).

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

## Expanded GLB and glTF support (v1.1.1 and later)

For standalone GLB, glTF, OBJ, FBX, and supported static BLEND meshes, the old 20,000-triangle ceiling is gone. The shared packed mesh store now supports up to **1,000,000 triangles per scene** and up to **64 MiB** source/transfer buffers, subject to available memory. The Android BLEND decompression limit remains **32 MiB**. These are safety ceilings, not a guarantee that a large model runs smoothly on every device. No silent simplification is performed.

GLB/glTF recognizes triangle strips and fans, mesh quantization, validated sparse accessors, vertex colors averaged per face, `KHR_texture_transform`, and older `KHR_materials_pbrSpecularGlossiness` diffuse color. Known appearance-only extensions can be accepted with an import notice. Geometry compression such as required Draco/Meshopt, point/line primitives, malformed buffers and unknown required extensions still fail explicitly.

**New in 1.1.6:** the native renderer imports core embedded GLB/glTF base-color image textures (PNG, JPEG, WebP), authored UV coordinates and vertex normals, supported texture transforms, alpha cutouts, and scalar roughness, metallic and emissive factors as native approximations. It retains rigid mesh-node origins and the nearest mesh parent through empty transform nodes. Check actual material appearance and object pivots in Studio.

These are bounded native materials, not complete Blender/Cycles or arbitrary PBR shader graphs. Imported normal, metallic, roughness, occlusion and emission texture maps, unrestricted alpha blending, image-based lighting, weighted skinning, source cameras and imported animation clips are not supported. Vertex colors remain averaged per face. For unsupported geometry compression or required extensions, export uncompressed triangles and include local companion files. Static BLEND import is not Blender: apply modifiers and triangulate first; scripts and arbitrary scene/node evaluation are not supported.

On Android, use **3D Studio → Import model** rather than the general media importer. Select the local BIN companion for split glTF or the MTL for OBJ. Check the import notice and the part count before committing. A single mesh becomes one track; separate parts in the source if they must animate independently.

For AI editing, [check the native 3D MCP workflow](ai.md#animate-three-rings-in-3d) and inspect import capabilities and model preflight before committing. The detailed [v1.1.1 model compatibility report](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.3/docs/model-import-compatibility.md) records Linux validation, including all 78,978 triangles and 10 objects in a reported lantern model. Physical Android performance and picker behavior remain device-dependent.

## Preserve scale across model imports (1.1.7)

When you import the first GLB/glTF into a new scene, ExoMotion records a reliable authored metric anchor. Later GLB/glTF imports share it, retaining their physical proportions, authored origins and animation offsets. A chair, classroom, student and props no longer need to be independently normalized to the same size. Import order should not change their relative physical size. If units are incompatible, fix them in the source model. Use whole-scene Fit only after checking assembly; it updates the shared anchor rather than scaling each object independently. Older projects without a trustworthy anchor keep manual scaling.

Dense flat, nonanimated static GLBs may consolidate repeated authored mesh names to fit the bounded native track budget while preserving original triangles, UVs, authored normals and material regions. The resulting groups are editable; they are not separate tracks for every original repeated mesh. Unnamed or rigged hierarchies are not silently consolidated. The official native audit checked 36 published GLB assets; the previously over-limit house and classroom retained 27,980 and 39,001 source triangles in 73 and 65 named tracks respectively. This does not remove device memory and format limits, or add weighted skinning or imported animation clips.

## Save scene and camera edits

Back and Done now commit valid Studio edits to the actual existing timeline layer. Back from Fly Camera applies the current camera pose. If validation fails, the draft is retained for correction. Use the separate explicit discard control only when you want to abandon changes. Scrub the original project timeline and reopen the scene to check the saved edit.

## Animate rigid joints with two-joint IK

Separate rigid body parts stay individually editable. After importing a hierarchical GLB, check node origins, parent links and rotation pivots. Fit the complete linked assembly before animating. Do not fit each limb separately.

For a rigid upper arm, forearm and hand (or upper leg, lower leg and foot), select the upper object's assembly panel and choose **Two-joint IK**. Choose the lower and end parts, local rotation axis, bend direction and reachable world XYZ target, then **Solve & key this frame**. Review the resulting editable rotation keys and scrub through the motion. This is a bounded planar two-joint solver, not arbitrary skeleton IK, retargeting, finger animation or weighted deformation.

Version 1.1.6 also supports improved native procedural surfaces, light/shadow controls, practical lighting, bounded reflections and optional GPU cinematic finishing. These are native approximations and device capabilities vary. Review actual rendered frames and adjust preview quality for your device. See [the tagged native editing guide](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.7/docs/editing.md) and [native 3D MCP skill](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.7/mcp/skills/scene3d.md) for exact controls and supported properties.

**Installed template resources:** select + Add → Template Packs to insert native models or supported picture/video planes offline. [Complete template packs](packs.md) explains the Home installation flow and the difference between a reference image and editable geometry.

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
