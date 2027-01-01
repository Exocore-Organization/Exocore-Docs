mod export;
mod site;

use flate2::{Compression, write::GzEncoder};
use std::{
    collections::HashMap,
    env, fs,
    io::{self, Read, Seek, SeekFrom, Write},
    ops::Range,
    path::{Path, PathBuf},
    thread,
};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

const HTML: &str = "text/html; charset=utf-8";
const BUNDLE: &str = concat!("Exomotion-guide-v", env!("CARGO_PKG_VERSION"), ".zip");

struct Page {
    plain: Vec<u8>,
    gzip: Vec<u8>,
    etag: String,
}
impl Page {
    fn new(bytes: Vec<u8>) -> io::Result<Self> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(&bytes)?;
        let etag = format!(r#"W/"{}""#, &blake3::hash(&bytes).to_hex()[..24]);
        Ok(Self {
            plain: bytes,
            gzip: encoder.finish()?,
            etag,
        })
    }
}
struct Asset {
    path: PathBuf,
    mime: &'static str,
}
struct App {
    pages: HashMap<String, Page>,
    assets: HashMap<String, Asset>,
    index: site::Index,
}

fn header(key: &str, value: &str) -> Header {
    Header::from_bytes(key, value).expect("invalid response header")
}
fn get<'a>(req: &'a Request, name: &'static str) -> Option<&'a str> {
    req.headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str())
}
fn matches(req: &Request, tag: &str) -> bool {
    get(req, "If-None-Match").is_some_and(|s| {
        s.split(',').any(|v| {
            matches!(v.trim(), "*")
                || v.trim().trim_start_matches("W/") == tag.trim_start_matches("W/")
        })
    })
}
fn accepts_gzip(value: &str) -> bool {
    value.split(',').any(|part| {
        let mut tokens = part.trim().split(';');
        tokens
            .next()
            .is_some_and(|s| s.trim().eq_ignore_ascii_case("gzip"))
            && tokens.all(|s| {
                s.trim()
                    .strip_prefix("q=")
                    .is_none_or(|q| q.parse::<f32>().is_ok_and(|n| n > 0.0))
            })
    })
}
fn send(
    req: Request,
    status: u16,
    mut headers: Vec<Header>,
    data: impl Read,
    len: usize,
) -> io::Result<()> {
    headers.extend([
        header("X-Content-Type-Options","nosniff"),
        header("Referrer-Policy","no-referrer"),
        header("Content-Security-Policy","default-src 'self'; script-src 'self'; connect-src 'self' https://api.github.com; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"),
    ]);
    req.respond(
        Response::new(StatusCode(status), headers, data, Some(len), None)
            .with_chunked_threshold(usize::MAX),
    )
}
fn empty(req: Request, status: u16, headers: Vec<Header>) -> io::Result<()> {
    send(req, status, headers, io::empty(), 0)
}

fn page(req: Request, p: &Page, css: bool) -> io::Result<()> {
    let mut headers = vec![
        header(
            "Content-Type",
            if css { "text/css; charset=utf-8" } else { HTML },
        ),
        header("Vary", "Accept-Encoding"),
        header("ETag", &p.etag),
        header("Cache-Control", "public, max-age=0, must-revalidate"),
    ];
    if matches(&req, &p.etag) {
        return empty(req, 304, headers);
    }
    let bytes = if get(&req, "Accept-Encoding").is_some_and(accepts_gzip) {
        headers.push(header("Content-Encoding", "gzip"));
        &p.gzip
    } else {
        &p.plain
    };
    send(req, 200, headers, bytes.as_slice(), bytes.len())
}

// Browsers seek in the practice clips by asking for one inclusive byte range.
fn range(raw: &str, len: usize) -> Option<Range<usize>> {
    let (s, e) = raw.strip_prefix("bytes=")?.split_once('-')?;
    let (start, end) = if s.is_empty() {
        (len.saturating_sub(e.parse().ok()?), len)
    } else {
        let last = if e.is_empty() {
            len
        } else {
            e.parse::<usize>().ok()?.saturating_add(1).min(len)
        };
        (s.parse().ok()?, last)
    };
    (start < end).then_some(start..end)
}

fn asset(req: Request, a: &Asset) -> io::Result<()> {
    let Ok(mut file) = fs::File::open(&a.path) else {
        return empty(req, 404, vec![]);
    };
    let meta = file.metadata()?;
    let len = usize::try_from(meta.len()).map_err(|_| io::Error::other("asset too large"))?;
    let stamp = meta
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let tag = format!(r#""{stamp:x}-{len:x}""#);
    let mut headers = vec![
        header("Content-Type", a.mime),
        header("Cache-Control", "public, max-age=3600"),
        header("ETag", &tag),
        header("Accept-Ranges", "bytes"),
    ];
    if matches(&req, &tag) {
        return empty(req, 304, headers);
    }
    let requested = get(&req, "Range").filter(|_| get(&req, "If-Range").is_none_or(|r| r == tag));
    if let Some(raw) = requested {
        let Some(bytes) = range(raw, len) else {
            headers.push(header("Content-Range", &format!("bytes */{len}")));
            return empty(req, 416, headers);
        };
        file.seek(SeekFrom::Start(bytes.start as u64))?;
        headers.push(header(
            "Content-Range",
            &format!("bytes {}-{}/{len}", bytes.start, bytes.end - 1),
        ));
        return send(
            req,
            206,
            headers,
            file.take(bytes.len() as u64),
            bytes.len(),
        );
    }
    send(req, 200, headers, file, len)
}

// Retire translated content without breaking bookmarks. Never mirror an arbitrary
// user-supplied path into a redirect (including paths starting with //).
fn legacy_target(path: &str) -> Option<String> {
    match path.trim_end_matches('/') {
        "/tl" => Some("/".into()),
        "/tl/exomotion" => Some("/exomotion/".into()),
        "/tl/exoflow" => Some("/exoflow".into()),
        "/tl/exollmai" => Some("/exollmai".into()),
        "/tl/search" => Some("/search".into()),
        other => {
            let lesson = other.strip_prefix("/tl/exomotion/")?;
            site::ENGLISH
                .iter()
                .any(|(slug, _)| !slug.is_empty() && *slug == lesson)
                .then(|| format!("/exomotion/{lesson}"))
        }
    }
}

impl App {
    fn load(root: &Path) -> io::Result<Self> {
        let (pages, index) = site::pages(root)?;
        let mut app = Self {
            pages: HashMap::new(),
            assets: HashMap::new(),
            index,
        };
        for (url, html) in pages {
            app.pages.insert(url, Page::new(html.into_bytes())?);
        }
        app.pages.insert(
            "/public/site.css".into(),
            Page::new(fs::read(root.join("public/site.css"))?)?,
        );
        // Never translate a request into a path on disk. Register only guide media.
        for dir in [
            "public",
            "Exomotion/assets",
            "Exomotion/images/desktop",
            "Exomotion/images/mobile",
        ] {
            for item in fs::read_dir(root.join(dir))? {
                let item = item?;
                if !item.file_type()?.is_file() {
                    continue;
                }
                let path = item.path();
                let mime = match path.extension().and_then(|x| x.to_str()) {
                    Some("png") => "image/png",
                    Some("webp") => "image/webp",
                    Some("glb") => "model/gltf-binary",
                    Some("mp4") => "video/mp4",
                    Some("woff2") => "font/woff2",
                    Some("zip" | "exoplugins") => "application/zip",
                    Some("json") => "application/json; charset=utf-8",
                    Some("js") => "application/javascript; charset=utf-8",
                    Some("svg") => "image/svg+xml",
                    Some("txt") if item.file_name().to_string_lossy().starts_with("LICENSE-") => {
                        "text/plain; charset=utf-8"
                    }
                    _ => continue,
                };
                let url = format!(
                    "/{}/{}",
                    dir.to_lowercase(),
                    item.file_name().to_string_lossy()
                );
                app.assets.insert(url, Asset { path, mime });
            }
        }
        if root.join(BUNDLE).is_file() {
            app.assets.insert(
                format!("/{BUNDLE}"),
                Asset {
                    path: root.join(BUNDLE),
                    mime: "application/zip",
                },
            );
        }
        Ok(app)
    }
    fn respond(&self, req: Request) -> io::Result<()> {
        if !matches!(req.method(), Method::Get | Method::Head) {
            return empty(req, 405, vec![header("Allow", "GET, HEAD")]);
        }
        if req.url().len() > 1024 {
            return empty(req, 414, vec![]);
        }
        let (path, query) = req.url().split_once('?').unwrap_or((req.url(), ""));
        let path = match path.trim_end_matches('/') {
            "" => "/",
            "/exomotion" => "/exomotion/",
            s => s,
        };
        if let Some(target) = legacy_target(path) {
            let location = if query.is_empty() || query.chars().any(char::is_control) {
                target
            } else {
                format!("{target}?{query}")
            };
            return empty(
                req,
                308,
                vec![
                    header("Location", &location),
                    header("Cache-Control", "public, max-age=3600"),
                ],
            );
        }
        if let Some(p) = self.pages.get(path) {
            let css = path.ends_with(".css");
            return page(req, p, css);
        }
        if let Some(a) = self.assets.get(path) {
            return asset(req, a);
        }
        let (status, body) = match path {
            "/search" => (200, self.index.search(query)),
            _ => (404, site::missing()),
        };
        send(
            req,
            status,
            vec![
                header("Content-Type", HTML),
                header("Cache-Control", "no-store"),
            ],
            body.as_bytes(),
            body.len(),
        )
    }
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let exe = env::current_exe()?;
    let root = exe
        .ancestors()
        .skip(1)
        .take(3)
        .find(|p| p.join("Exomotion/README.md").is_file())
        .unwrap_or(Path::new("."));
    let export = env::args().nth(1);
    if export.as_deref() == Some("--refresh-offline") {
        fs::write(root.join("Exomotion/index.html"), site::offline(root)?)?;
        return Ok(());
    }
    if export.is_some() || !root.join(BUNDLE).is_file() {
        export::bundle(root)?;
    }
    let app = App::load(root)?;
    if let Some(directory) = export {
        export::build(&app, Path::new(&directory))?;
        return Ok(());
    }
    let port = env::var("PORT")
        .unwrap_or_else(|_| "4173".into())
        .parse::<u16>()?;
    let server = Server::http((std::net::Ipv4Addr::LOCALHOST, port))?;
    println!(
        "Exocore Docs http://{}   {} pages, {} assets",
        server.server_addr(),
        app.pages.len() - 1,
        app.assets.len()
    );
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for request in server.incoming_requests() {
                    let _ = app.respond(request);
                }
            });
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seek() {
        assert_eq!(range("bytes=-2", 10), Some(8..10));
        assert_eq!(range("bytes=1-3", 10), Some(1..4));
        assert_eq!(range("bytes=1-99", 10), Some(1..10));
        assert_eq!(range("bytes=2-", 10), Some(2..10));
        for s in [
            "bytes=-0",
            "bytes=10-",
            "bytes=4-3",
            "bytes=3-4,6-7",
            "bytes=1-400000000000000000000000",
        ] {
            assert!(range(s, 10).is_none())
        }
    }
    #[test]
    fn gzip() {
        assert!(!accepts_gzip("gzip;q=0, deflate"));
        assert!(accepts_gzip("br, gzip; q=0.7"));
    }
    #[test]
    fn docs() {
        let app = App::load(Path::new(".")).unwrap();
        assert!(!app.assets.contains_key("/Cargo.toml"));
        let d = String::from_utf8_lossy(&app.pages["/exomotion/directory"].plain);
        assert_eq!(d.matches("id=\"effect-").count(), 251);
        assert!(!d.contains(".md\""));
        let result = app.index.search("q=box+blur");
        assert!(result.contains("href=\"/exomotion/directory#effect-"));
        assert!(!app.index.search("q=%3Cscript%3E").contains("<script>"));
    }
}

#[cfg(test)]
mod guide_checks {
    use super::*;

    #[test]
    fn all_local_links_and_anchors_resolve() {
        if !Path::new(BUNDLE).is_file() {
            export::bundle(Path::new(".")).unwrap();
        }
        let app = App::load(Path::new(".")).unwrap();
        for (current, page) in &app.pages {
            let text = std::str::from_utf8(&page.plain).unwrap();
            for key in ["href=\"", "src=\""] {
                for tail in text.split(key).skip(1) {
                    let url = tail.split('"').next().unwrap();
                    if url.starts_with("https://") {
                        continue;
                    }
                    let (target, fragment) = url.split_once('#').unwrap_or((url, ""));
                    let target = if target.is_empty() { current } else { target };
                    assert!(
                        app.pages.contains_key(target) || app.assets.contains_key(target),
                        "{current} links to missing {url}"
                    );
                    if !fragment.is_empty() {
                        let linked = std::str::from_utf8(&app.pages[target].plain).unwrap();
                        assert!(
                            linked.contains(&format!("id=\"{fragment}\"")),
                            "{current} links to missing anchor {url}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn release_and_search() {
        let app = App::load(Path::new(".")).unwrap();
        let page = std::str::from_utf8(&app.pages["/exomotion/download"].plain).unwrap();
        assert_eq!(page.matches("/releases/download/").count(), 9);
        assert!(!page.to_lowercase().contains("debug"));
        let result = app.index.search("q=extract+audio");
        assert!(result.contains("href=\"/exomotion/media#"));
    }
}

#[cfg(test)]
mod language_checks {
    use super::*;
    #[test]
    fn english_only_pages_and_legacy_redirects() {
        let app = App::load(Path::new(".")).unwrap();
        for (url, page) in &app.pages {
            if url.starts_with("/public/") {
                continue;
            }
            let text = std::str::from_utf8(&page.plain).unwrap();
            assert!(text.contains(r#"<html lang="en">"#), "{url}");
            assert!(
                !text.contains("hreflang=") && !text.contains("Tagalog"),
                "{url}"
            );
            assert_eq!(
                legacy_target(&format!("/tl{url}")).as_deref(),
                Some(url.as_str()),
                "{url}"
            );
        }
        for path in [
            "/tl//example.com",
            "/tl/exomotion/../download",
            "/tl/unknown",
        ] {
            assert!(legacy_target(path).is_none());
        }
        let search = app.index.search("q=a%26b%22%3C");
        assert!(search.contains(r#"value="a&amp;b&quot;&lt;""#));
        assert!(!search.contains("/tl/"));
    }
}

#[cfg(test)]
mod distribution_checks {
    use super::*;
    #[test]
    fn download_page_has_verified_reference_and_live_lookup() {
        let app = App::load(Path::new(".")).unwrap();
        let path = format!("/releases/download/v{}/", env!("CARGO_PKG_VERSION"));
        let html = std::str::from_utf8(&app.pages["/exomotion/download"].plain).unwrap();
        assert_eq!(html.matches(&path).count(), 9);
        for abi in ["32bit", "64bit", "x86", "x86_64"] {
            assert_eq!(
                html.matches(&format!(r#"{path}ExoMotion-{abi}-release.apk""#))
                    .count(),
                1
            );
        }
        assert!(!html.contains("-debug.apk"));
        assert!(html.contains("/public/releases.js") && html.contains("release-status"));
        assert!(app.assets.contains_key("/public/releases.js"));
    }
    #[test]
    fn current_pack_and_voice_guides_resolve_and_are_searchable() {
        let app = App::load(Path::new(".")).unwrap();
        let overview = std::str::from_utf8(&app.pages["/exomotion/"].plain).unwrap();
        for (route, marker, query) in [
            ("/exomotion/packs", "35.94 MB", "template+packs"),
            ("/exomotion/elevenlabs", "Add API key", "elevenlabs+voice"),
            ("/exomotion/workspace", "Classic", "workspace+themes"),
            (
                "/exomotion/sprites",
                "Make your own GIF",
                "sprite+animation",
            ),
            (
                "/exomotion/creative-tools",
                "Scene Lighting",
                "image+character",
            ),
            ("/exomotion/whats-new", "v1.1.13", "current+features"),
        ] {
            let page = std::str::from_utf8(&app.pages[route].plain).unwrap();
            assert!(page.contains(marker), "{route} missing {marker}");
            assert!(overview.contains(&format!("href=\"{route}\"")));
            assert!(app.index.search(&format!("q={query}")).contains(route));
        }
        let offline = site::offline(Path::new(".")).unwrap();
        assert!(offline.contains("id=\"packs\""));
        assert!(offline.contains("id=\"elevenlabs\""));
        assert!(
            app.assets
                .contains_key("/exomotion/images/mobile/packs-3d-v116.webp")
        );
        assert!(
            app.assets
                .contains_key("/exomotion/images/mobile/elevenlabs-editor-v117.webp")
        );
    }

    #[test]
    fn offline_index_is_generated_and_english_only() {
        let expected = site::offline(Path::new(".")).unwrap();
        let checked = fs::read_to_string("Exomotion/index.html").unwrap();
        assert_eq!(checked, expected, "Run cargo run -- --refresh-offline");
        assert!(!checked.contains("Tagalog") && !checked.contains("tl/index.html"));
        assert!(checked.contains("Custom effects and SDK"));
        assert!(checked.contains("ExoMotion-15-Sample-Effects.exoplugins"));
        assert!(checked.contains(concat!("v", env!("CARGO_PKG_VERSION"))));
    }

    #[test]
    fn delta_updates_linked_and_searchable() {
        let app = App::load(Path::new(".")).unwrap();
        let guide = std::str::from_utf8(&app.pages["/exomotion/delta-updates"].plain).unwrap();
        for marker in [
            "update-desktop",
            "generate-apk-deltas.py",
            "generate-release-deltas.sh",
            "desktop-deltas.py",
            "EXOMOTION_INCLUDE_DELTAS",
            "EXOMOTION_INCLUDE_DESKTOP_DELTAS",
            "original downloaded DEB",
        ] {
            assert!(guide.contains(marker), "missing {marker}");
        }
        for route in [
            "/",
            "/exomotion/",
            "/exomotion/download",
            "/exomotion/install",
        ] {
            let page = std::str::from_utf8(&app.pages[route].plain).unwrap();
            assert!(
                page.contains(r#"href="/exomotion/delta-updates"#),
                "{route}"
            );
        }
        assert!(
            app.index
                .search("q=incremental+updates")
                .contains("/exomotion/delta-updates")
        );
        let offline = site::offline(Path::new(".")).unwrap();
        assert!(offline.contains(r#"id="delta-updates""#));
        assert!(offline.contains(r##"href="#delta-updates""##));
    }

    #[test]
    fn static_search_indexes_new_workflows_and_samples() {
        let app = App::load(Path::new(".")).unwrap();
        let html = app.index.static_search();
        assert!(html.contains(r##"href="/exomotion/ai#"##));
        assert!(html.contains("gimbal.glb"));
        assert!(html.contains("/public/search.js"));
        assert!(
            app.index
                .search("q=wgsl")
                .contains("/exomotion/custom-effects")
        );
        assert_eq!(
            app.assets["/exomotion/assets/ExoMotion-15-Sample-Effects.exoplugins"].mime,
            "application/zip"
        );
    }
}
