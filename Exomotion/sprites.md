<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md) · [Download](Home.md)

# Sprite animation and editable worlds

Create 2D animation from original or appropriately licensed PNG, GIF, WebP and other supported assets. Use one native media layer per character animation and separate layers for scenery. Imported third-party game resources are not bundled in the app.

## Make your own GIF from pack poses

New in v1.1.13: select separate PNG poses that are already in an installed 2D resource pack.

1. Open a project, choose **Add → Packs**, and open an installed pack that is Offline ready.
2. Select **Make your own GIF**. Tap the desired pose images in playback order; numbered badges show the sequence.
3. Adjust playback speed (0.25–5×, based on 12 FPS). Choose the review action to inspect the ordered frames.
4. Name the GIF, reorder or remove any frames, then **Create GIF**.
5. The generated GIF is inserted as a real editable media layer. In its layer inspector choose **Loop** for repeating action or **Play Once** to hold the final pose after one playback. Extend or trim the clip as needed.

The composer supports 2–256 frames from one installed pack, common bottom-center anchoring, transparent GIF output, and bounded 1024px-side and 16-million-pixel padded-frame budgets. It does not yet combine loose files from arbitrary folders or frames from multiple packs in one selection. Use Sprite Animator for a single sprite sheet.

## Sprite Animator: draw or select frames from a sheet

Import your own PNG, JPEG or WebP sprite sheet as a still. Select it in the timeline, open Image Studio and choose Sprite Animator. On phones the full-screen Sprite Picker has Poses, Sheet and Options tabs. Set the sheet's grid or detect transparent components. Inspect the actual selection rectangles and refine, split, merge or remove imperfect detections. Keep a consistent frame origin.

Add poses in order (including repeated poses), adjust the frame rate (1–60 FPS), optional color key and nearest-neighbor scale, preview the sequence, and create a native GIF. **Add pose** inserts one still PNG instead. Irregular or solid-background artwork may need manual crop correction. [Sprite Animator implementation](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.13/docs/sprite-animator.md).

## Build a world that keeps scrolling

1. Add a seamless horizontal image strip to a project. Resize the strip to cover the intended ground, sky or background.
2. Select it and open **World Scroll** in Layer Actions (Classic mobile: More tools).
3. Set Left/Right and speed in **Widths/s** or **Tiles/s**. Fast, Very fast and Turbo target progressively faster speeds; the actual displayed speed avoids common repeat aliasing. Use the explicit numeric value for precise motion; there is no arbitrary finite speed ceiling.
4. Leave **Extend past camera** on to continue horizontal repeats across the visible active 2D camera. Turn it off for the original finite strip. Use pixel-step mode for pixel art; disable it for smoother subpixel motion. Apply.
5. Use slower far scenery, faster foreground, and a separate character layer. For a battle, stop or remove scrolling and use editable props in a grouped arena. Choose Play Once for an attack animation and Loop for idle.

World Scroll repeats the actual image instead of generating new scenery. Mismatched left/right edges remain visible seams; no automatic terrain generation or vertical extension is promised. If repeats travel more than half a tile each frame, motion may alias or appear stationary. Increase project FPS or reduce repeats explicitly and inspect real preview/export frames. [World Scroll details](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.13/docs/world-scroll.md).

## Ready-made worlds, editable groups and blank scenes

Installed packs can contain indexed .exoworld templates with separately named background, ground and prop layers. A grouped world inserts one normal editable Group. Select **Edit group** to move, add or delete an individual prop; add characters outside or inside the group as the project needs. You can alternatively start with a blank project and build your own world from imported layers.

The version-1 .exoworld manifest accepts grouped: true and optional per-layer scroll settings. It does not flatten the artwork or invent missing scenery. [World-group schema and sample](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.13/docs/editable-world-groups.md).

## MCP workflow

Read the current tools/list catalog and skill_read topic world_scroll. Use the exact saved project and image IDs, validate settings, preview the first/middle/last frames, then save. Select installed pack assets through the [template workflow](packs.md). Do not assume every GUI control has a dedicated MCP tool: discover the current supported schema.

[Media and audio](media.md) · [Template packs](packs.md)
