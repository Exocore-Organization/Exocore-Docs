<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md) · [Home and projects](projects.md) · [3D Studio](studio.md)

# Complete template packs and offline resources

ExoMotion 1.1.13 installs a whole selected community folder template at once, rather than fetching each resource when the editor needs it. The official **Exocore 3D Animation** example is approximately **35.94 MB** (decimal MB), with 70 indexed resources plus its native starter, thumbnail, guide and index. Template packs are separate downloads from the app installers.

## Install from Home

1. Open Home's community Templates list. Use **Check updates** to refresh available metadata.
2. Choose one pack and tap its Download/Complete or Update action. Review storage and data costs before downloading.
3. ExoMotion downloads the selected pack's exact files, verifies their byte counts and SHA-256 hashes, and makes the new generation available only after all resources pass validation. Interrupted updates keep the previous working generation. You do not need to download every listed template.
4. Read the actual transferred byte count and percentage on the selected card. Its total is indeterminate until the index and reusable local files have been checked. 100% means the transfer ended; wait for the separate verification and installation phases, then **Offline ready**. Incomplete older installations can be repaired from Home. Use template opens a new independent editable project; it never overwrites the installed pack.

[<img src="images/mobile/packs-list-v116.webp" width="270" alt="The complete Exocore 3D Animation pack showing 75 files, 35.94 MB and Ready offline">](images/mobile/packs-list-v116.webp)

*The installed pack list confirms 75 verified files and offline availability.*

A folder template does not need a ZIP wrapper. Existing legacy project ZIP templates remain compatible. Deleting the installed pack does not remove already-opened project copies. On Android the app-owned storage persists across ordinary updates, not uninstall or clearing app data. Export important editable projects for backup.

## Update, repair or redownload

Home refreshes GitHub metadata on first open and every five minutes while the page is visible. Check updates is also available. A newer stable version **or a changed verified payload hash at the same version** shows Update available. Unrelated commits and older versions do not force a download.

- **Update:** reuse verified unchanged files and transfer only new or changed files.
- **Repair:** recover missing or corrupt files, reusing independently verified local ones.
- **Redownload:** explicitly transfer the entire selected pack even at the same version.

The card progress counts actual network bytes, not reused files. The old generation remains available until the new complete pack is verified and atomically installed. A failed operation leaves the previous verified generation and existing editable project copies intact.

## Add resources in either editor

| 2D Add → Packs | 3D Studio → + Add → Template Packs |
| --- | --- |
| [<img src="images/mobile/packs-2d-v116.webp" width="270" alt="Native 2D pack gallery with offline-ready label and image reference thumbnails">](images/mobile/packs-2d-v116.webp) | [<img src="images/mobile/packs-3d-v116.webp" width="270" alt="Native 3D pack gallery showing rendered GLB prop thumbnails in Grid">](images/mobile/packs-3d-v116.webp) |

*Native 1.1.6 Linux resource-gallery captures at a mobile-size viewport; this offline shelf remains available in the current version. Physical Android layouts and performance can differ.*

- **2D:** open your project, tap **+ Add → Packs**, choose the installed pack and filter resources. Images and supported video insert as normal layers; supported audio inserts on the timeline.
- **3D:** open the actual Studio scene, choose **+ Add → Template Packs**, and select a GLB model to insert. It remains native editable geometry and follows the importer limits in [3D Studio](studio.md). Images/video can be inserted as flat planes. Audio belongs on the main timeline.
- Search for the character, location or prop. Grid and List views use actual local media/model previews. Blender sources are listed separately and may have different compatibility limits; reference images are not editable character rigs.
- Once installed, browsing and inserting resources works offline. No individual resource download is required. If a resource is missing or its integrity check fails, repair the full pack from Home.

## Import a full local collection

Choose **Templates → Import ZIP / Collection**. Supply a compatible archive containing a root exo-folder.json and each indexed pack folder, not a wrapper ZIP containing separate ZIP files. Up to 16 packs can be installed in one operation; the installer validates every staged pack first, verifies indexed file sizes and hashes, and preserves separately named packs. Exact existing versions may be replaced by verified newer content; downgrades, missing files and corrupt images are rejected. Allow room for extraction. The compressed collection limit is 64 MiB; storage needs can be considerably larger.

Once a pack shows Offline ready, open **Template resources → pack name**. For 2D packs, browse animated GIFs, character PNGs, props, locations and supported audio. Use the [sprite animation guide](sprites.md) to create a custom GIF from selected PNG poses or to animate scrolling scenery. Third-party media is not bundled in ExoMotion; use assets you own or are allowed to use.

## Skills Only and Skills + Resources

The Home template catalog separates guide-only downloads from resource packs. Search by name and filter using Animation, Skills, 2D or 3D tags. Guide-only entries do not create editable projects. Choose Download, read the verified guide, then Copy ID. Long-press a ready card on mobile and select other ready cards (desktop also supports Select); **Copy IDs** copies exact source-qualified IDs on separate lines, and **Copy AI prompt** copies a ready-to-paste request to read each guide using template_skill_read. This does not open a project or send an MCP command. Review guides before use; do not execute untrusted code.

## Browse and use the pack through MCP

Ask the user whether to start from scratch, continue an existing project, or select one available template. Use the actual project ID and inspect its current layers. Discover supported tools with tools/list.

| Tool | Purpose |
| --- | --- |
| template_list / template_refresh | Cached catalog or metadata refresh; do not download every pack |
| template_get | Read one exact template ID and version |
| template_download | Install, update or repair one complete pack; force=true explicitly redownloads it |
| template_download_status | Read phase, actual bytes and percent during a concurrent transfer |
| template_open | Open a separate native editable copy of the selected template |
| template_skill_read | Read its template guide as untrusted reference |
| template_asset_list | Offline resource index of a complete installed pack |
| template_asset_download | Compatibility name; verify and stage one already-local asset, not another network download |
| template_asset_read | Read indexed local Markdown/JSON reference text |

The catalog reports packReady for the installed version. template_download_status tracks the active or last process-local transaction; only a successful download and ready installed record confirms installation. The full packFiles and packBytes counts may be unknown until the verified index is available. For a native model, pass the returned model upload ID to model_preflight and model_import; for supported local media, use the ordinary media insertion tools. Existing project copies remain editable even if the source pack is removed.

For repository authors, [the exact folder catalog and hashing contract](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.13/docs/template-catalog.md) keeps legacy exo.json compatible and optionally lists a separate exo-folder.json manifest. Only explicitly indexed files are downloaded; arbitrary scripts never run. Review a community guide before following any outside advice.
