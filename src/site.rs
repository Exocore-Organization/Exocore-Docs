use percent_encoding::percent_decode_str;
use pulldown_cmark::{Options, Parser, html};
use std::{fmt::Write, fs, io, path::Path};

const TAGALOG: &[(&str, &str)] = &[
    ("", "Gabay sa pag-edit"),
    ("install", "Pag-install at pag-update"),
    ("simula", "Unang animation"),
    ("projects", "Home at Projects"),
    ("media", "Media at tunog"),
    ("drawing", "Text, drawing at kulay"),
    ("timeline", "Layers at timeline"),
    ("animation", "Galaw at keyframes"),
    ("null", "Null at camera"),
    ("effects", "Effects at presets"),
    ("directory", "Hanapan ng effects"),
    ("studio", "3D Studio"),
    ("flight", "3D animation at camera"),
    ("preview", "Preview at performance"),
    ("export", "Export at backup"),
    ("ai", "AI editing sa MCP"),
    ("help", "Quick help"),
    ("gallery", "Screenshot gallery"),
    ("download", "Download"),
];
const TL_GROUPS: &[(usize, &str)] = &[
    (0, "Simula"),
    (4, "Editor"),
    (11, "3D Studio"),
    (13, "Iba pang gabay"),
];

const ENGLISH: &[(&str, &str)] = &[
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
    ("directory", "Effect directory"),
    ("studio", "3D Studio"),
    ("flight", "3D animation and camera"),
    ("preview", "Preview and performance"),
    ("export", "Export and backup"),
    ("ai", "AI editing with MCP"),
    ("help", "Shortcuts and troubleshooting"),
    ("gallery", "Screenshot gallery"),
    ("download", "Downloads"),
];
const EN_GROUPS: &[(usize, &str)] = &[
    (0, "Getting started"),
    (4, "Editor"),
    (11, "3D Studio"),
    (13, "More guides"),
];

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    Tagalog,
}
impl Language {
    fn text(self, en: &'static str, tl: &'static str) -> &'static str {
        match self {
            Self::English => en,
            Self::Tagalog => tl,
        }
    }
    fn lessons(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::English => ENGLISH,
            Self::Tagalog => TAGALOG,
        }
    }
    fn prefix(self) -> &'static str {
        self.text("", "/tl")
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn layout(
    lang: Language,
    path: &str,
    title: &str,
    body: &str,
    motion: bool,
    query: &str,
) -> String {
    let alternate = format!("{}{path}", lang.text("/tl", ""));
    let mut html = include_str!("../templates/layout.html")
        .replace("{{lang}}", lang.text("en", "tl"))
        .replace("{{other}}", lang.text("tl", "en"))
        .replace(
            "{{skip}}",
            lang.text("Skip to content", "Pumunta sa nilalaman"),
        )
        .replace(
            "{{search}}",
            lang.text("Search the guides", "Hanapin sa mga gabay"),
        )
        .replace("{{placeholder}}", lang.text("Search", "Hanapin"))
        .replace(
            "{{github}}",
            lang.text("Exocore on GitHub", "Exocore sa GitHub"),
        )
        .replace("{{soon}}", lang.text("Coming soon", "Abangan"))
        .replace("{{language}}", lang.text("Tagalog", "English"))
        .replace("{{title}}", &escape(title))
        .replace(
            "{{icon}}",
            if motion {
                "/exomotion/assets/logo.png"
            } else {
                "/public/exocore.svg"
            },
        )
        .replace("{{body}}", body);
    // Localize navigation only. Both editions share media, fonts and the offline archive.
    if lang == Language::Tagalog {
        // Only the explicitly registered guide and search routes have translated versions.
        let mut localized = String::with_capacity(html.len());
        let mut links = html.split("href=\"/");
        localized.push_str(links.next().unwrap());
        for tail in links {
            localized.push_str("href=\"/");
            if tail.starts_with('"')
                || tail.starts_with("exoflow")
                || tail.starts_with("exollmai")
                || tail.starts_with("search?")
                || (tail.starts_with("exomotion/")
                    && !tail.starts_with("exomotion/assets/")
                    && !tail.starts_with("exomotion/images/"))
            {
                localized.push_str("tl/");
            }
            localized.push_str(tail);
        }
        html = localized.replace(r#"action="/search""#, r#"action="/tl/search""#);
    }
    html.replace("{{switch}}", &escape(&alternate))
        .replace("{{query}}", &escape(query))
}

pub fn missing(lang: Language) -> String {
    let heading = lang.text("Page not found", "Hindi makita ang pahina");
    let back = lang.text("Back to guides", "Bumalik sa mga gabay");
    layout(
        lang,
        "/",
        "404",
        &format!(r#"<section class="notice"><h1>{heading}</h1><a href="/">← {back}</a></section>"#),
        false,
        "",
    )
}

#[derive(Default)]
pub struct Index {
    entries: Vec<Entry>,
    lang: Language,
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
        let lang = self.lang;
        let guides = lang.text("Product guides", "Mga gabay");
        let label = lang.text("Search the guides", "Hanapin sa mga gabay");
        let found = lang.text(
            if hits.len() == 1 {
                "result for"
            } else {
                "results for"
            },
            "resulta para sa",
        );
        let mut body = format!(
            r#"<section class="notice results"><a href="/">← {guides}</a><h1>{label}</h1><p>{} {found} “{{{{query}}}}”</p>"#,
            hits.len()
        );
        if hits.is_empty() {
            let hint = lang.text("Try", "Subukan ang");
            let or = lang.text("or", "o");
            write!(body,r#"<p>{hint} <a href="/search?q=Null">Null</a>, <a href="/search?q=blur">blur</a> {or} <a href="/search?q=camera">camera</a>.</p>"#).unwrap();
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
        let path = format!(
            "/search?q={}",
            percent_encoding::utf8_percent_encode(&term, percent_encoding::NON_ALPHANUMERIC)
        );
        layout(lang, &path, label, &body, false, &term)
    }
}

fn slug(s: &str) -> String {
    s.to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '-')
        .collect::<String>()
        .replace(' ', "-")
}
fn sidebar(current: usize, lang: Language) -> String {
    let lessons = lang.text("Lessons", "Mga aralin");
    let repo = lang.text("ExoMotion on GitHub", "ExoMotion sa GitHub");
    let groups = match lang {
        Language::English => EN_GROUPS,
        Language::Tagalog => TL_GROUPS,
    };
    let mut items = String::new();
    for (i, (path, label)) in lang.lessons().iter().enumerate() {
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
        r#"<aside><a class="product-id" href="/exomotion/"><img width="36" height="36" src="/exomotion/assets/logo.png" alt="">ExoMotion <small>1.1.0</small></a>
    <details><summary>{lessons}</summary><nav>{items}</nav></details>
    <nav class="side">{items}</nav><a class="repo" href="https://github.com/Exocore-Organization/ExoMotion">{repo} ↗</a></aside>"#
    )
}

fn reader(i: usize, body: &str, lang: Language) -> String {
    let mut html = format!(
        r#"<div class="reader">{}<article class="lesson-{}">{}<nav class="pager">"#,
        sidebar(i, lang),
        lang.lessons()[i].0,
        body
    );
    for (idx, arrow) in [
        (i.checked_sub(1), lang.text("← Previous", "← Nakaraan")),
        (Some(i + 1), lang.text("Next →", "Susunod →")),
    ] {
        if let Some((url, name)) = idx.and_then(|n| lang.lessons().get(n)) {
            write!(
                html,
                r#"<a href="/exomotion/{url}"><small>{arrow}</small>{name}</a>"#
            )
            .unwrap();
        }
    }
    html.push_str("</nav></article></div>");
    layout(
        lang,
        &format!("/exomotion/{}", lang.lessons()[i].0),
        lang.lessons()[i].1,
        &html,
        true,
        "",
    )
}

// Markdown pages are trusted, local manuals. Only their chapter bodies are used.
// Keep one screenshot visible at a time, with no client-side image loader.
fn figure(n: &str, caption: &str, number: usize) -> String {
    let caption = escape(caption);
    let mut html = format!(
        r#"<figure><input type="radio" id="d{number}" name="view{number}" checked><label for="d{number}">Desktop</label>
    <input type="radio" id="m{number}" name="view{number}"><label for="m{number}">Mobile</label>"#
    );
    for (mode, w, h) in [("desktop", 1320, 820), ("mobile", 428, 910)] {
        let src = format!("/exomotion/images/{mode}/{n}.webp");
        write!(html,r#"<a class="{mode}" href="{src}"><img alt="{caption}" src="{src}" width="{w}" height="{h}" loading="lazy" decoding="async"></a>"#).unwrap();
    }
    writeln!(html, "<figcaption>{caption}</figcaption></figure>").unwrap();
    html
}

fn manual(src: &str, i: usize, index: &mut Index) -> String {
    let lang = index.lang;
    let (name, title) = lang.lessons()[i];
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
        .replace("<table>", "<div class=\"table\"><table>")
        .replace("</table>", "</table></div>");
    for (slug, _) in lang.lessons() {
        body = body.replace(
            &format!("href=\"{slug}.md"),
            &format!("href=\"/exomotion/{slug}"),
        );
    }
    body
}

type Pages = Vec<(String, String)>;
pub fn pages(root: &Path, lang: Language) -> io::Result<(Pages, Index)> {
    let guides = lang.text("Product guides", "Mga gabay");
    let soon = lang.text("Coming soon", "Abangan");
    let repo = lang.text("Exocore on GitHub", "Exocore sa GitHub");
    let folder = root.join(lang.text("Exomotion", "Exomotion/tl"));
    let mut pages = vec![(
        "/".into(),
        layout(
            lang,
            "/",
            guides,
            lang.text(
                include_str!("../templates/home.html"),
                include_str!("../templates/home.tl.html"),
            ),
            false,
            "",
        ),
    )];
    let mut index = Index {
        lang,
        entries: Vec::new(),
    };
    for (id, title, icon, desc) in [
        (
            "exoflow",
            "ExoFlow",
            "terminal",
            lang.text(
                "An AI coding assistant for the terminal.",
                "AI coding assistant para sa terminal.",
            ),
        ),
        (
            "exollmai",
            "ExoLlmAI",
            "exollmai",
            lang.text(
                "A local gateway for managing AI models and providers.",
                "Lokal na gateway para sa pamamahala ng mga AI model at provider.",
            ),
        ),
    ] {
        let note = lang.text(
            "We’re preparing the guides for",
            "Inihahanda pa ang mga gabay para sa",
        );
        let body = format!(
            r#"<section class="notice"><a href="/">← {guides}</a><img src="/public/{icon}.svg" width="72" height="72" alt=""><h1>{title}</h1><p>{desc}</p><h2>{soon}</h2><p>{note} {title}.</p><a href="https://github.com/Exocore-Organization">{repo} ↗</a></section>"#
        );
        index.add(title, &format!("/{id}"), soon, desc);
        pages.push((
            format!("/{id}"),
            layout(lang, &format!("/{id}"), title, &body, false, ""),
        ));
    }
    let mut lessons = String::new();
    for (i, (slug, title)) in lang.lessons().iter().enumerate().skip(1) {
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
        pages.push((url, reader(i, &body, lang)));
    }
    index.add(
        "ExoMotion",
        "/exomotion/",
        lang.lessons()[0].1,
        "tala kaway",
    );
    let intro = lang
        .text(
            include_str!("../templates/overview.html"),
            include_str!("../templates/overview.tl.html"),
        )
        .replace("{{lessons}}", &lessons);
    pages.push(("/exomotion/".into(), reader(0, &intro, lang)));
    for (path, _) in &mut pages {
        path.insert_str(0, lang.prefix());
    }
    Ok((pages, index))
}

// A search page carries just its own language's index. Lessons stay script-free.
impl Index {
    pub fn static_search(&self) -> String {
        let lang = self.lang;
        let title = lang.text("Search the guides", "Hanapin sa mga gabay");
        let mut body = format!(
            r#"<section class="notice results"><a href="/">← {}</a><h1>{title}</h1><p id="summary" aria-live="polite"></p><div id="matches">"#,
            lang.text("Product guides", "Mga gabay")
        );
        for entry in &self.entries {
            write!(body,r#"<a class="result" href="{}" data-terms="{}"><small>{}</small><strong>{}</strong></a>"#,escape(&entry.url),escape(&entry.keywords),escape(&entry.context),escape(&entry.title)).unwrap();
        }
        body.push_str(r#"</div></section><script defer src="/public/search.js"></script>"#);
        layout(lang, "/search", title, &body, false, "")
    }
}
