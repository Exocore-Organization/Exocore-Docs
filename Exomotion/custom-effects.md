<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Guide](README.md#guide)　 /　 [Screenshots](gallery.md)

# Custom effects and SDK

Create real editable GPU effects in ExoMotion 1.1.3 without recompiling the app. The Open Effects SDK v1 is early access, using a bounded WGSL fragment contract. Built-in effects remain available.

## Get the sample collection

[**Download 15 editable sample effects (.exoplugins)**](assets/ExoMotion-15-Sample-Effects.exoplugins) · [Effect JSON Schema](assets/effect-schema.json)

The collection contains Smooth Blur, Directional Blur, Radial Blur, Advanced Glow, RGB Split, Camera Shake, Turbulent Displacement, Chromatic Aberration, Neon Outline, Film Grain, Wave Distortion, Pixelate, Gradient Map, Procedural Noise and Text Glow. All 15 were validated and rendered on Linux. Android GPU behavior must still be tested on your device.

1. Select a visual layer, then open **Effects → Add Effect**.
2. Choose **Import** and select the .exoplugins file (ZIP files with supported layouts are also accepted).
3. Open **My effects**, select a category or search, then tap **Apply**. Use the effect controls and [keyframes](animation.md) on the actual layer.

| [Desktop ↗](images/desktop/my-effects-v113.webp) | [Mobile ↗](images/mobile/my-effects-v113.webp) |
| :---: | :---: |
| [<img src="images/desktop/my-effects-v113.webp" width="640" alt="Desktop · My effects gallery">](images/desktop/my-effects-v113.webp) | [<img src="images/mobile/my-effects-v113.webp" width="188" alt="Mobile · My effects gallery">](images/mobile/my-effects-v113.webp) |

*My effects contains editable custom effects. The screenshots are native Linux captures at desktop/mobile sizes, not a physical Android capture.*

## One authoritative effects folder

On desktop, use **~/ExoMotion/effects/** or set **EXOMOTION_EFFECTS_DIR** before launch.

On Android, the exact shared folder is **/storage/emulated/0/exocore/ExoMotion/effects/**. When ExoMotion requests one-time storage access, choose the dedicated **exocore** directory (create it once in Android's picker if missing), **exocore/ExoMotion**, or the exact effects directory. Tap **Use this folder**. Missing nested directories are created automatically. Do not choose the storage root, Download, Android, or another unrelated directory. A valid existing grant continues to work. If it is revoked, grant access again. No broad All files access is required.

Each source effect has one folder containing effect.json, individual WGSL passes and an optional thumbnail. Installed sources persist across app updates; keep a backup of the folder or export .exoplugins before uninstalling. Versioned updates preserve permanent effect IDs, parameter IDs and compatible keyframes.

## Full-page Effect Studio

1. Tap **Create** to open the full-page editor on the Shader tab. The existing RGB Split starter gives you working source.
2. Use **Controls** for details and initial parameters, **Shader** to edit highlighted WGSL and **Metadata** to edit the JSON manifest.
3. Choose **Compile & preview**. Inspect Original and Effect, and read the actual compiler feedback. Changes invalidate stale preview results.
4. Choose **Save effect** to validate, render and install the source. It appears immediately in My effects. Use Edit to return to the source, or Share to export an editable .exoplugins file.
5. To update an installed effect, preserve its ID, folder name, parameter ordering/types, and increase versionCode. Changes must be backward-compatible. Unsaved edits require a discard confirmation when leaving Studio.

| [Desktop ↗](images/desktop/effect-studio-v113.webp) | [Mobile ↗](images/mobile/effect-studio-v113.webp) |
| :---: | :---: |
| [<img src="images/desktop/effect-studio-v113.webp" width="640" alt="Desktop · full-page Effect Studio with actual rendered preview">](images/desktop/effect-studio-v113.webp) | [<img src="images/mobile/effect-studio-v113.webp" width="188" alt="Mobile · syntax-highlighted WGSL">](images/mobile/effect-studio-v113.webp) |

*Actual compiled RGB Split preview, shader source and Save effect controls.*

## Write a WGSL effect

The host provides the bindings. Each shader pass defines exactly one function. For example, create RGB Split with a float strength parameter and this shader:

```wgsl
fn effect(uv: vec2f) -> vec4f {
    let strength = params.values[0].x;
    let d = vec2f(strength * 0.05, 0.0);
    let a = current(uv);
    return vec4f(current(uv + d).r, a.g, current(uv - d).b, a.a);
}
```

A source manifest uses schemaVersion and apiVersion 1, stable ID, folderName, name, author, version, versionCode, category, renderer, passes and parameters. The entry point is **effect**, not an arbitrary fragment entry point. Use [the actual schema](assets/effect-schema.json) or inspect the sample collection instead of guessing parameter types.

The fragment API exposes current(uv), original(uv), pixel_size(), params.info, params.source_info and params.values. UV is normalized from the top left; return premultiplied RGBA. Limits: four passes, scales 1/0.5/0.25, 16 parameters, 16 KiB WGSL per pass, 4M input pixels. Loops, custom bindings, arbitrary storage/textures, extra resources and unsafe execution are not allowed. Arbitrary shaders need a real GPU adapter; there is no universal CPU fallback.

Generated thumbnails are 160 × 100 lossless WebP; WebP, JPEG and legacy PNG imports are accepted. The same actual render path is used for preview/export. Read the [complete shader contract](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.3/docs/shader-api.md) and [SDK source examples](https://github.com/Exocore-Organization/ExoMotion/tree/v1.1.3/ExoMotion/effects).

## Create effects through MCP

An AI client can discover the actual SDK by calling effect_sdk_get, effect_schema_get, effect_shader_api_get, effect_capabilities_get and effect_templates_list. Use effect_validate, effect_compile, effect_preview and effect_benchmark to inspect the real shader and diagnostics. Submit effect_create only when the complete manifest and shader map are valid. Apply with effect_apply using explicit project/layer IDs; use effect_parameter_set and effect_keyframe_set for editable controls. Use effect_export to share the original source package.

Local effect_update requires a matching ID and folder with a higher versionCode; direct per-file writes are not offered. Unrestricted filesystem access and remote destructive effects operations are not supported. Discover the native [MCP SDK documentation](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.3/docs/mcp-effects-api.md) and check tool capabilities on your installed platform.

## Share or import an effect package

An .exoplugins package is a ZIP containing editable source effects. Import accepts supported single-folder or multi-effect layouts, validates shader files and metadata, rejects unsafe paths and uses the same authoritative library. Duplicate and fork are available where supported. Do not rename permanent IDs of an existing effect update.

To share with a friend, export the package and use the system document picker or your own chosen file-sharing app. Google Drive is optional through the native picker/manual sharing; direct Drive OAuth, automatic folder publishing and verified share-link APIs are not implemented.

When sharing a Project ZIP that uses custom effects, send the accompanying .exoplugins separately and ask the recipient to import it first. Missing effects retain their original project data; automatic source bundling is not implemented yet.

---

← [Effects and presets](effects.md)　 ·　 [Home](README.md)　 ·　 [Effect directory](directory.md) →
