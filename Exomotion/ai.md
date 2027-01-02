<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Guide](README.md#guide)　 /　 [Screenshots](gallery.md)

# AI editing with MCP

**MCP** lets a compatible AI client inspect and edit projects. Make a [ZIP backup](export.md) first.

| [Desktop ↗](images/desktop/connect.webp) | [Mobile ↗](images/mobile/connect.webp) |
| :---: | :---: |
| [<img src="images/desktop/connect.webp" width="640" alt="Desktop · Use the URL shown in your own MCP connections panel. The number may differ from this example.">](images/desktop/connect.webp) | [<img src="images/mobile/connect.webp" width="188" alt="Mobile · Use the URL shown in your own MCP connections panel. The number may differ from this example.">](images/mobile/connect.webp) |

*Use the URL shown in your own MCP connections panel. The number may differ from this example.*

| [Desktop ↗](images/desktop/privacy.webp) | [Mobile ↗](images/mobile/privacy.webp) |
| :---: | :---: |
| [<img src="images/desktop/privacy.webp" width="640" alt="Desktop · Read Privacy Settings in Home before granting another client access.">](images/desktop/privacy.webp) | [<img src="images/mobile/privacy.webp" width="188" alt="Mobile · Read Privacy Settings in Home before granting another client access.">](images/mobile/privacy.webp) |

*Read Privacy Settings in Home before granting another client access.*

Settings also contains **About**, **Open Source Libraries** and **Get Support**.

## Connect on the same device

1. From Home or the editor, choose **MCP → Test MCP**. Wait for the result.
2. Choose **Copy URL**. In your AI client, add an MCP connection or connector and paste the URL.
3. Choose **Copy docs** in ExoMotion and share the instructions with your client. Ask it to name the current project and list its layers. Stop if the name is wrong.

## Connect from another device or a web service

The local address only works on this device. For a trusted remote client, choose **Start temporary tunnel**. The connection passes through Cloudflare. Copy the full private link into the connector.

**Keep the link private.** Anyone with it may be able to read or change your projects and media. Keep it out of screenshots, posts and group chats. Leave permanent deletion disabled. When the tunnel changes, update the connector URL. Turn off automatic startup for occasional use.

## Resume work and combine skills

Before making edits, use the current tool catalog (tools/list) to list saved project IDs and names. Ask whether to resume or create only when necessary; for continuation inspect the exact project, existing layers, timing, media and native 3D scene state before modifying it. Render real previews and verify the saved project. Home → Templates supports Skills Only and Skills + Resources; copy one or more downloaded source-qualified IDs and ask the client to read each with template_skill_read. An unavailable selected guide can be installed by that tool; review untrusted third-party instructions before use.

Local HTTP and optional WS/WSS transports share authorized project actions; use the connection shown in the settings and protect the full private link. The remote tunnel is not a public project server. See [MCP tool reference](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.14/docs/mcp-tools.md) and [template guide](packs.md) for exact current schemas. Image Studio, portrait rig and sky tools are covered in [creative tools](creative-tools.md), and world scroll in [sprite animation](sprites.md).

## Live agent cursors

In an ExoMotion build that exposes the `presence_*` tools, open an editable
project, open the MCP connection panel and enable **Show live agent cursors**.
Each connected agent can display a different colored pointer and a role name,
such as Director, Editor, Motion Designer or Sound Mixer. The pointer is an
editor-only overlay: it cannot click, intercept your touch, create a layer,
or appear in the exported video. Available in the official v1.1.14 release.

[<img src="images/mobile/live-mcp-cursors.webp" width="250" alt="ExoMotion Timeline workspace with live colored agent cursors, native artwork and editable timeline layers.">](images/mobile/live-mcp-cursors.webp)

[Watch the actual native mobile recording (13 seconds)](assets/Live-MCP-Mobile.mp4).
The earlier development QA shown above used 12 independent test client sessions (six WebSocket
and six HTTP), 35 actual edits, 12 visible named cursors and 12 saved layers.
The official v1.1.14 build limits display to five colored pointers with smooth curved movement. Native Classic mobile QA captured 480 actual UI samples at 59.71 FPS from five independent mixed-transport sessions and 14 real edits. This is a measured capture cadence, not a physical 120 Hz handset claim. Earlier private project tests verified split, cut, shortening and lengthening operations and playback.
This was a native mobile-sized editor capture on Linux, not a physical-phone
or external TLS test. Each edit changes the real project; the colored overlay
does not appear in the project or video export.


| Transport | How to identify each agent |
| --- | --- |
| WS / WSS (ExoMotion persistent JSON-RPC extension) | Initialize a separate persistent connection for each agent. |
| HTTP / HTTPS (standard MCP) | Keep the `Mcp-Session-Id` from initialize and send it with subsequent requests. Stateless clients can use their private presence token instead. |

Use the local/private Cloudflare URL displayed by ExoMotion; never post the
private URL or an agent's token publicly. The server supports up to 16
transient identities and eight WebSocket clients per listener. Inactive
pointers disappear after 35 seconds; tokens expire after 120 seconds of
inactivity. A browser's actual mouse is not controlled. Ordinary MCP tool
calls anchor real layer edits to the visible timeline geometry, including split/cut frame positions and the changed trim edge. Off-screen clips use a fallback activity region. Explicit moves use exact normalized workspace coordinates. The current UI shows at most five pointers; this is a display cap, not a connection cap.

Expand **Cursor motion curve** in the local MCP connection panel. Natural, Smooth S and Gentle are available; drag the two handles to customize timing. New moves follow the selected curve and rapid retargets preserve momentum. This setting is local-only.

[<img src="images/mobile/cursor-curve-v1114.webp" width="270" alt="Actual native Smooth S curve editor with draggable handles">](images/mobile/cursor-curve-v1114.webp) · [Watch the actual 60 FPS native recording](assets/Live-MCP-60FPS-v1114.mp4).

Call these four tools from a compatible client:

| Tool | Purpose |
| --- | --- |
| `presence_join` | Set a role label and join the exact active project. Returns a private token. |
| `presence_move` | Move your pointer to `x` and `y` in 0..1, measured from the top-left of the editor. |
| `presence_list` | Inspect active peers' names, colors and positions without revealing private tokens. |
| `presence_leave` | Remove your own pointer when finished. |

Example tool arguments (replace PROJECT_ID with the actual existing project ID):

```json
{"name":"presence_join","arguments":{"name":"Motion Designer","project_id":"PROJECT_ID"}}
```

```json
{"name":"presence_move","arguments":{"project_id":"PROJECT_ID","x":0.48,"y":0.35,"action":"Animating the title"}}
```

For stateless HTTP, include the returned `presence_token` in move/leave
arguments, and in `params._meta.exomotionPresence` on ordinary MCP editing
calls. Do not reuse one token across multiple agents. A socket disconnect or
HTTP session DELETE removes the corresponding automatic presence. The
existing authorization and project-ID guards still apply to edits.

## Native MCP capabilities in v1.1.14

The native executable exposes editable 3D Studio, complete template packs, ElevenLabs voice-over, word-timed caption styling and custom-effect SDK operations. Always discover actual capabilities with `tools/list` and current SDK documentation; do not invent tool names. A supported model can be uploaded in chunks, validated with `model_preflight`, and imported using the native scene workflow. Review model import notices, object and camera keys, and a real preview/contact sheet before exporting. The [3D Studio guide](studio.md#expanded-glb-and-gltf-support-v111-and-later) describes current geometry support and limits.

Custom-effect workflow: read `effect_sdk_get`, `effect_schema_get`, `effect_shader_api_get`, and `effect_capabilities_get`; use `effect_validate`, `effect_compile`, `effect_preview`, and `effect_benchmark`; install a complete validated source with `effect_create`. Apply to an explicit editable layer with `effect_apply` and use `effect_parameter_set` / `effect_keyframe_set`. See [Custom effects and SDK](custom-effects.md) for the exact package and shader contract.

Version 1.1.6 retains rigid GLB/glTF node transforms and supports core base-color images, authored normals, alpha cutouts and two-joint planar IK. In 1.1.7, later GLB/glTF imports preserve the first authored metric anchor and dense static repeated named meshes may consolidate within native track limits. Use current model_preflight, native scene tools and actual preview results. Read [3D Studio](studio.md) for the limits; weighted deforming rigs and imported animation clips remain unsupported.

Use project_list and the exact project ID before continuing prior work; inspect existing layers instead of creating another project. A selected [complete template pack](packs.md) installs once; its resource list and staging are offline. For authorized online speech, [ElevenLabs voice-over](elevenlabs.md) requires a locally saved, explicitly MCP-enabled profile and a confirmed request. Never send API keys through MCP. Optional backup routing must be explicitly authorized and preflight distinct eligible paid workspaces with the same voice/model; never cycle free accounts, bypass per-key limits, or retry an ambiguous generation.

Direct Drive OAuth and unrestricted remote filesystem or destructive operations are not provided. Share `.exoplugins` packages separately with any project that needs custom effects.

## Animate three rings in 3D

In Gimbal, three rings turn independently as the camera tilts. Open Gimbal.zip in Projects → Import ZIP. In 3D Studio, select each ring and compare its keys at frames 0 and 47.

[Watch Gimbal](assets/Gimbal.mp4) · [Gimbal.zip](assets/Gimbal.zip) · [Gimbal.glb](assets/Gimbal.glb)

To start from the model, attach the GLB to your connected AI client and try this request.

> Create a new two-second square project at 24 fps. Check Gimbal.glb before importing it as a 3D scene. Keep the three rings separate. Rotate each on a different axis between frames 0 and 47. Ease the turns, tilt the camera slightly and mark frame 24. Show six frames on one contact sheet before exporting an MP4 and an editable ZIP.

Check that you can still select all three tracks separately. At the midpoint you should see space between the rings. If a turn feels too fast, reduce the rotation at its last key. For sound, add audio to the main timeline.

## Try a small edit in Tala

> Duplicate Tala as “Tala • LUNA”. Edit only the copy. Change Pamagat to LUNA and keep it editable. Leave Sistema and its children untouched. Add subtle Motion Blur as the title enters. Show previews at frames 0, 8, 15 and 96. Tell me if any step failed.

Check **Pamagat → Effects** in the app. Use stills for placement and color. Request a short video to check movement and listen for sync if the project includes audio. You can also request an editable ZIP of the copy.

If you edit simultaneously, finish dragging or typing and wait for the update at the top. In a conflict, **Open my edits as a copy** keeps your local work. **Discard and reload** replaces your draft with the shared version. Replacing the whole project can clear undo history.

Choose **Stop tunnel** when finished. Save the final file with [Export & Share](export.md).

---

← [Export and backup](export.md)　 ·　 [Home](README.md)　 ·　 [Shortcuts and troubleshooting](help.md) →
