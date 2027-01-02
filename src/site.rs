use percent_encoding::percent_decode_str;
use pulldown_cmark::{Options, Parser, html};
use std::{fmt::Write, fs, io, path::Path};

pub(crate) const ENGLISH: &[(&str, &str)] = &[
    ("", "Editing guide"),
    ("install", "Installation and updates"),
    ("simula", "Your first animation"),
    ("projects", "Home and projects"),
    ("media", "Media and audio"),
    ("drawing", "Text, drawing and color"),
    ("timeline", "Layers and timeline"),
    ("animation", "Motion and keyframes"),
    ("null", "Nulls and cameras"),
    ("effects", "Effects and presets"),
    ("custom-effects", "Custom effects and SDK"),
    ("directory", "Effect directory"),
    ("studio", "3D Studio"),
    ("flight", "3D animation and camera"),
    ("preview", "Preview and performance"),
    ("export", "Export and backup"),
    ("ai", "AI editing with MCP"),
    ("help", "Shortcuts and troubleshooting"),
    ("gallery", "Screenshot gallery"),
    ("packs", "Complete template packs"),
    ("elevenlabs", "ElevenLabs voice-over"),
    ("delta-updates", "Incremental updates"),
    ("workspace", "Workspace and themes"),
    ("sprites", "Sprite animation and worlds"),
    ("creative-tools", "Image, character and sky tools"),
    ("whats-new", "Current features"),
    ("download", "Downloads"),
];
const EN_GROUPS: &[(usize, &str)] = &[
    (0, "Getting started"),
    (4, "Editor"),
    (12, "3D Studio"),
    (14, "More guides"),
];

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn layout(title: &str, body: &str, motion: bool, query: &str) -> String {
    let script = if body.contains("data-release-version") || body.contains("release-table-marker") {
        r#"<script defer src="/public/releases.js"></script>"#
    } else {
        ""
    };
    include_str!("../templates/layout.html")
        .replace("{{title}}", &escape(title))
        .replace(
            "{{icon}}",
            if motion {
                "/exomotion/assets/logo.png"
            } else {
                "/public/exocore.svg"
            },
        )
        .replace("{{body}}", body)
        .replace("{{query}}", &escape(query))
        .replace("{{release_script}}", script)
}

pub fn missing() -> String {
    layout(
        "404",
        r#"<section class="notice"><h1>Page not found</h1><a href="/">← Back to guides</a></section>"#,
        false,
        "",
    )
}

#[derive(Default)]
pub struct Index {
    entries: Vec<Entry>,
}
struct Entry {
    title: String,
    url: String,
    context: String,
    keywords: String,
}
impl Index {
    fn add(&mut self, title: &str, url: &str, context: &str, keywords: &str) {
        self.entries.push(Entry {
            title: title.to_owned(),
            url: url.to_owned(),
            context: context.to_owned(),
            keywords: format!("{title} {keywords}").to_lowercase(),
        });
    }
    fn add_text(&mut self, line: &str) {
        if let Some(entry) = self.entries.last_mut() {
            entry.keywords.push(' ');
            entry.keywords.push_str(&line.to_lowercase());
        }
    }
    pub fn search(&self, query: &str) -> String {
        let raw = query
            .split('&')
            .find_map(|q| q.strip_prefix("q="))
            .unwrap_or("");
        let term: String = percent_decode_str(&raw.replace('+', " "))
            .decode_utf8_lossy()
            .trim()
            .chars()
            .take(80)
            .collect();
        let lower = term.to_lowercase();
        let words: Vec<_> = lower.split_whitespace().take(10).collect();
        let mut hits: Vec<_> = self
            .entries
            .iter()
            .filter(|e| !words.is_empty() && words.iter().all(|w| e.keywords.contains(w)))
            .collect();
        hits.sort_by_cached_key(|e| {
            let t = e.title.to_lowercase();
            if t == lower {
                0
            } else if t.starts_with(&lower) {
                1
            } else if t.contains(&lower) {
                2
            } else {
                3
            }
        });
        let guides = "Product guides";
        let label = "Search the guides";
        let found = if hits.len() == 1 {
            "result for"
        } else {
            "results for"
        };
        let mut body = format!(
            r#"<section class="notice results"><a href="/">← {guides}</a><h1>{label}</h1><p>{} {found} “{{{{query}}}}”</p>"#,
            hits.len()
        );
        if hits.is_empty() {
            body.push_str(r#"<p>Try <a href="/search?q=Null">Null</a>, <a href="/search?q=blur">blur</a> or <a href="/search?q=camera">camera</a>.</p>"#);
        }
        for e in hits {
            write!(
                body,
                r#"<a href="{}" class="result"><small>{}</small><strong>{} →</strong></a>"#,
                e.url,
                escape(&e.context),
                escape(&e.title)
            )
            .unwrap();
        }
        body.push_str("</section>");
        layout(label, &body, false, &term)
    }
}

fn slug(s: &str) -> String {
    s.to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '-')
        .collect::<String>()
        .replace(' ', "-")
}
fn sidebar(current: usize) -> String {
    let lessons = "Lessons";
    let repo = "ExoMotion on GitHub";
    let groups = EN_GROUPS;
    let mut items = String::new();
    for (i, (path, label)) in ENGLISH.iter().enumerate() {
        if let Some((_, group)) = groups.iter().find(|(n, _)| *n == i) {
            write!(items, "<small>{group}</small>").unwrap();
        }
        let active = if i == current {
            r#" aria-current="page""#
        } else {
            ""
        };
        write!(items, r#"<a{active} href="/exomotion/{path}">{label}</a>"#).unwrap();
    }
    format!(
        r#"<aside><a class="product-id" href="/exomotion/"><img width="36" height="36" src="/exomotion/assets/logo.png" alt="">ExoMotion <small data-release-version>v1.1.14</small></a>
    <details><summary>{lessons}</summary><nav>{items}</nav></details>
    <nav class="side">{items}</nav><a class="repo" href="https://github.com/Exocore-Organization/ExoMotion">{repo} ↗</a></aside>"#
    )
}

fn reader(i: usize, body: &str) -> String {
    let mut html = format!(
        r#"<div class="reader">{}<article class="lesson-{}">{}<nav class="pager">"#,
        sidebar(i),
        ENGLISH[i].0,
        body
    );
    for (idx, arrow) in [(i.checked_sub(1), "← Previous"), (Some(i + 1), "Next →")] {
        if let Some((url, name)) = idx.and_then(|n| ENGLISH.get(n)) {
            write!(
                html,
                r#"<a href="/exomotion/{url}"><small>{arrow}</small>{name}</a>"#
            )
            .unwrap();
        }
    }
    html.push_str("</nav></article></div>");
    layout(ENGLISH[i].1, &html, true, "")
}

// Markdown pages are trusted, local manuals. Only their chapter bodies are used.
// Keep one screenshot visible at a time, with no client-side image loader.
fn figure(n: &str, caption: &str, number: usize) -> String {
    let caption = escape(caption);
    let mut html = format!(
        r#"<figure><input type="radio" id="d{number}" name="view{number}" checked><label for="d{number}">Desktop</label>
    <input type="radio" id="m{number}" name="view{number}"><label for="m{number}">Mobile</label>"#
    );
    let sizes = if n.ends_with("-v113") {
        [("desktop", 1280, 800), ("mobile", 360, 780)]
    } else {
        [("desktop", 1320, 820), ("mobile", 428, 910)]
    };
    for (mode, w, h) in sizes {
        let src = format!("/exomotion/images/{mode}/{n}.webp");
        write!(html,r#"<a class="{mode}" href="{src}"><img alt="{caption}" src="{src}" width="{w}" height="{h}" loading="lazy" decoding="async"></a>"#).unwrap();
    }
    writeln!(html, "<figcaption>{caption}</figcaption></figure>").unwrap();
    html
}

fn manual(src: &str, i: usize, index: &mut Index) -> String {
    let (name, title) = ENGLISH[i];
    let url = format!("/exomotion/{name}");
    let src = src
        .split_once(if name == "download" {
            "## Download\n"
        } else {
            "\n# "
        })
        .expect("Missing chapter title")
        .1;
    let src = if name == "download" {
        src
    } else {
        src.split_once('\n').unwrap().1
    };
    let src = src.rsplit_once("\n---\n").map_or(src, |(b, _)| b);
    let mut md = String::new();
    let mut lines = src.lines();
    let mut anchor = String::new();
    let mut count = 0;
    let mut fx = 0;
    while let Some(line) = lines.next() {
        if let Some(n) = line
            .strip_prefix("| [Desktop ↗](images/desktop/")
            .and_then(|s| s.split_once(".webp)"))
            .map(|p| p.0)
        {
            let caption = lines
                .nth(3)
                .expect("Missing screenshot caption")
                .trim_matches('*');
            count += 1;
            index.add_text(caption);
            md.push_str(&figure(n, caption, count));
            md.push('\n');
        } else if let Some(label) = line.strip_prefix("## ") {
            anchor = slug(label);
            writeln!(md, "<h2 id=\"{anchor}\">{}</h2>\n", escape(label)).unwrap();
            if name != "gallery" {
                index.add(label, &format!("{url}#{anchor}"), title, "");
            }
        } else if name == "directory" && line.starts_with("| **") {
            let effect = line.split("**").nth(1).unwrap();
            fx += 1;
            index.add(
                effect,
                &format!("{url}#effect-{fx}"),
                "ExoMotion · Effects",
                &anchor,
            );
            index.add_text(line);
            writeln!(md, "| <span id=\"effect-{fx}\"></span>{}", &line[2..]).unwrap();
        } else {
            if name != "gallery" && !line.is_empty() && !line.starts_with('<') {
                index.add_text(line);
            }
            writeln!(md, "{line}").unwrap();
        }
    }
    let mut body = format!("<div class=\"eyebrow\">ExoMotion　 /　 {i:02}</div><h1>{title}</h1>");
    html::push_html(
        &mut body,
        Parser::new_ext(&md, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH),
    );
    body = body
        .replace("href=\"README.md#download", "href=\"/exomotion/download")
        .replace("href=\"README.md", "href=\"/exomotion/")
        .replace("href=\"Home.md", "href=\"/exomotion/download")
        .replace("href=\"assets/", "href=\"/exomotion/assets/")
        .replace("href=\"images/", "href=\"/exomotion/images/")
        .replace("src=\"images/", "src=\"/exomotion/images/")
        .replace("src=\"assets/", "src=\"/exomotion/assets/")
        .replace("<table>", "<div class=\"table\"><table>")
        .replace("</table>", "</table></div>");
    for (slug, _) in ENGLISH {
        body = body.replace(
            &format!("href=\"{slug}.md"),
            &format!("href=\"/exomotion/{slug}"),
        );
    }
    body
}

type Pages = Vec<(String, String)>;
pub fn pages(root: &Path) -> io::Result<(Pages, Index)> {
    let guides = "Product guides";
    let soon = "Coming soon";
    let repo = "Exocore on GitHub";
    let folder = root.join("Exomotion");
    let mut pages = vec![(
        "/".into(),
        layout(guides, include_str!("../templates/home.html"), false, ""),
    )];
    let mut index = Index::default();
    for (id, title, icon, desc) in [
        (
            "exoflow",
            "ExoFlow",
            "exoflow-icon.webp",
            "An AI coding assistant for the terminal.",
        ),
        (
            "exollmai",
            "ExoLlmAI",
            "exollmai.svg",
            "A local gateway for managing AI models and providers.",
        ),
    ] {
        let body = format!(
            r#"<section class="notice"><a href="/">← {guides}</a><img src="/public/{icon}" width="72" height="72" alt=""><h1>{title}</h1><p>{desc}</p><h2>{soon}</h2><p>We're preparing the guides for {title}.</p><a href="https://github.com/Exocore-Organization">{repo} ↗</a></section>"#
        );
        index.add(title, &format!("/{id}"), soon, desc);
        pages.push((format!("/{id}"), layout(title, &body, false, "")));
    }
    let mut lessons = String::new();
    for (i, (slug, title)) in ENGLISH.iter().enumerate().skip(1) {
        let url = format!("/exomotion/{slug}");
        let filename = if *slug == "download" { "Home" } else { slug };
        let src = fs::read_to_string(folder.join(format!("{filename}.md")))?
            .replace("../images/", "images/")
            .replace("../assets/", "assets/");
        write!(
            lessons,
            r#"<a class="lesson" href="{url}"><small>{i:02}</small>{title}<span>→</span></a>"#
        )
        .unwrap();
        index.add(
            title,
            &url,
            "ExoMotion",
            &format!(
                "{slug} {}",
                if *slug == "download" {
                    "android apk deb exe linux windows"
                } else {
                    ""
                }
            ),
        );
        let body = manual(&src, i, &mut index);
        pages.push((url, reader(i, &body)));
    }
    index.add("ExoMotion", "/exomotion/", ENGLISH[0].1, "tala kaway");
    let intro = include_str!("../templates/overview.html").replace("{{lessons}}", &lessons);
    pages.push(("/exomotion/".into(), reader(0, &intro)));
    Ok((pages, index))
}

// A search page carries just its own language's index. Lessons stay script-free.
impl Index {
    pub fn static_search(&self) -> String {
        let title = "Search the guides";
        let mut body = format!(
            r#"<section class="notice results"><a href="/">← {}</a><h1>{title}</h1><p id="summary" aria-live="polite"></p><div id="matches">"#,
            "Product guides"
        );
        for entry in &self.entries {
            write!(body,r#"<a class="result" href="{}" data-terms="{}"><small>{}</small><strong>{}</strong></a>"#,escape(&entry.url),escape(&entry.keywords),escape(&entry.context),escape(&entry.title)).unwrap();
        }
        body.push_str(r#"</div></section><script defer src="/public/search.js"></script>"#);
        layout(title, &body, false, "")
    }
}

// Generate the English-only offline index from the exact same Markdown as the website.
pub fn offline(root: &Path) -> io::Result<String> {
    fn rewrite(body: String, chapter: &str) -> String {
        let mut s = body
            .replace("/exomotion/assets/", "assets/")
            .replace("/exomotion/images/", "images/");
        // Chapter IDs and figure controls are unique across the combined offline page.
        for attr in ["id", "for", "name"] {
            s = s.replace(&format!(" {attr}=\""), &format!(" {attr}=\"{chapter}-"));
        }
        // Intra-chapter links (such as the effect directory categories) share the same prefix.
        s = s.replace("href=\"#", &format!("href=\"#{chapter}-"));
        for (slug, _) in ENGLISH.iter().rev() {
            let target = if slug.is_empty() { "README" } else { slug };
            // Exact guide route and its fragments.
            s = s.replace(
                &format!("href=\"/exomotion/{slug}#"),
                &format!("href=\"#{target}-"),
            );
            s = s.replace(
                &format!("href=\"/exomotion/{slug}\""),
                &format!("href=\"#{target}\""),
            );
        }
        s
    }
    let mut nav = String::new();
    let mut articles = String::new();
    let mut index = Index::default();
    for (i, (slug, title)) in ENGLISH.iter().enumerate() {
        let id = if slug.is_empty() { "README" } else { slug };
        write!(nav, r##"<a href="#{id}">{i:02} · {}</a>"##, escape(title)).unwrap();
        if i == 0 {
            articles.push_str(r##"<article id="README"><div class="eyebrow">OFFLINE EDITION · v1.1.14</div><h1>ExoMotion Editing Guide</h1><p>Learn with step-by-step English lessons and the existing practice projects. Open trusted project ZIPs in ExoMotion. The current app includes native GLB/glTF material and joint editing, offline template collections, PNG-to-GIF animation, editable worlds, portrait rigs, sky replacement, ElevenLabs and custom Effect Studio.</p><p><a class="offline-download" href="#download">Verified v1.1.14 downloads</a> · <a href="https://exocore-docs.vercel.app/exomotion/download">Live latest-release checker (online)</a></p><h2 id="README-guide">Lessons</h2>"##);
            for (slug, label) in ENGLISH.iter().skip(1) {
                write!(
                    articles,
                    r##"<p><a href="#{slug}">{}</a></p>"##,
                    escape(label)
                )
                .unwrap();
            }
            articles.push_str("</article>");
            continue;
        }
        let filename = if *slug == "download" { "Home" } else { slug };
        let src = fs::read_to_string(root.join("Exomotion").join(format!("{filename}.md")))?;
        index.add(title, &format!("/exomotion/{slug}"), "ExoMotion", "");
        let body = rewrite(manual(&src, i, &mut index), id);
        if id == "download" {
            articles.push_str("<span id=\"README-download\"></span><span id=\"Home\"></span>");
        }
        write!(articles, r##"<article id="{id}">{body}</article>"##).unwrap();
    }
    Ok(format!(
        r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>ExoMotion · English Offline Guide</title><link rel="icon" href="assets/logo.png"><style>{}</style></head><body><header><div><img src="assets/logo.png" alt=""><strong>ExoMotion · v1.1.14</strong><a href="#download">Download</a><details class="jump"><summary>Lessons</summary><nav>{nav}</nav></details></div></header><div class="wrap"><aside>{nav}</aside><main>{articles}</main></div></body></html>"##,
        include_str!("../templates/offline.css")
    ))
}
