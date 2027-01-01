<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md) · [Download](Home.md)

# Image, character and sky tools

The native editor includes non-destructive image editing, 2D character movement and procedural sky replacement. All of these can be used manually without MCP or a mandatory online model.

## Image Studio

Import a PNG, JPEG or WebP still, select its layer and open **Image Studio**.

| Tool | What it does |
| --- | --- |
| Remove Background | Local graph-cut foreground mask and optional manual outline; preserves the subject. |
| Remove Character | Fills the selected subject area from visible background context. |
| Rebuild background | Replaces the scene with an approximate defocused background plate from the source palette. |
| Enhance Image | Edge-aware denoising and sharpening, plus alpha-aware 1× or 2× enlargement. |

Each successful tool creates a new editable output layer and hides rather than deletes the source; undo remains available. The CPU processing uses bounded memory. Automatic masks can miss hair, transparent edges or overlapping elements. Hidden background cannot be faithfully recovered if no source pixels exist. Enhancement is not generative super-resolution.

### Refine the mask

Open **Refine Mask** on the result. Choose Erase to remove remaining background or Restore to recover original source pixels. Adjust brush diameter (1–512 source pixels) and hardness with the precise controls. Undo a stroke before applying. Unlock the canvas to pinch/pan, then lock it while painting. Apply stores one editable mask change; Cancel discards the draft.

[Image Studio technical guide](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.13/docs/image-studio.md).

## Move an existing character

**Portrait Rig** is a non-destructive 2D deformation tool for a single still portrait.

1. Select a still image and open Portrait Rig (or Insert → Rig → Portrait Rig).
2. Choose Create character; the app estimates editable source landmark positions for head, eyes, mouth, hair and body.
3. Adjust points manually if necessary. Use Controls, Mouth Open/Close, expressions, body/hair movement and editable pose keyframes; key the current pose at the playhead.
4. Apply a supported timed motion or author the pose sequence yourself. Inspect several frames, save and reopen the project.

Automatic blink/idle motion is optional. The tool is not imported Live2D, automated video motion tracking, hidden-part segmentation or 3D reconstruction. Fully articulated walking and waving use separate editable parts and ExoJoint.

**ExoJoint (.exojoint)** packages describe a native rigid 2D cutout assembly with separately saved artwork, stable part IDs, hierarchical pivots and editable poses. Import a compatible verified package instead of a flattened animation when you need jointed motion. See [ExoJoint schema](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.13/docs/exojoint.md) and [Portrait Rig controls](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.13/docs/portrait-rig.md).

## Replace a sky in a photo or video

1. Select an ordinary photo or video layer and choose **Sky Replacement**. On mobile, swipe the tools grid or use the visible arrows.
2. Choose from 42 original procedural skies in 14 categories. Use Deep analysis for a more refined matte, or Fast for a lower-cost estimate.
3. Adjust Sensitivity, Blend and **Scene Lighting**. The default 65% changes foreground exposure and color toward the new sky. Use 0% to preserve foreground RGB exactly. Night, eclipse, moonlight, aurora and daylight use different lighting conditions, not a single black overlay.
4. Refine mask with Paint Sky and Restore Foreground. Adjust brush size/hardness, zoom, inspect the original and undo. For video, scope a stroke to an intended frame or range; masks are not automatically tracked. Check frames across movement, cuts and seek.
5. Preview and export. If no reliable sky is found, the original is left intact. Manual correction may be needed around tree leaves, buildings and reflections.

The optional scene grade matches overall lighting but does not reconstruct physically accurate cast shadows. In native 3D Studio, choose Sky to enable a world-anchored background, sky rotation and optional ambient tint. The environment follows camera direction, not translation, and is not HDR image-based illumination.

[Sky replacement and native 3D environment guide](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.13/docs/sky-replacement.md).

## MCP

Discover active capabilities using tools/list. Use skill_read with image_studio, portrait or sky. Image operations use image_remove_background, image_remove_character, image_enhance and image_mask_refine; sky uses sky_presets_list, sky_replacement_get/set and sky_mask_refine; native 3D sky uses scene3d_edit. Portrait tools expose editable points, poses, motion and idle controls. Work on the exact existing project and layer IDs. Inspect rendered previews before declaring success. The renderer and project data are shared with the human editor.

[AI editing](ai.md) · [3D Studio](studio.md)
