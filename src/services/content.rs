use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

const CONTENT_ROOT: &str = "content";

#[derive(Debug, Clone, Serialize)]
pub struct DocNavItem {
    pub title: String,
    pub slug: String,
    pub href: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DocNavSection {
    pub title: String,
    pub key: String,
    pub items: Vec<DocNavItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DocPage {
    pub locale: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub markdown: String,
    pub nav: Vec<DocNavSection>,
    pub prev: Option<DocNavItem>,
    pub next: Option<DocNavItem>,
    pub alternate_href: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BlogSummary {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub date: String,
    pub author: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BlogPost {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub date: String,
    pub author: String,
    pub category: String,
    pub markdown: String,
}

pub fn load_doc(locale: &str, raw_slug: &str) -> Option<DocPage> {
    if locale != "en" && locale != "id" {
        return None;
    }

    let cleaned = raw_slug.trim_matches('/');
    let slug = if cleaned.is_empty() {
        "getting-started/introduction"
    } else {
        cleaned
    };

    let nav = build_doc_nav(locale);
    let flat: Vec<DocNavItem> = nav.iter().flat_map(|s| s.items.clone()).collect();
    let idx = flat.iter().position(|item| item.slug == slug)?;
    let file_path = resolve_doc_file(locale, slug)?;
    let raw = fs::read_to_string(&file_path).ok()?;
    let (meta, body) = parse_frontmatter(&raw);

    let title = meta
        .get("title")
        .cloned()
        .unwrap_or_else(|| flat[idx].title.clone());
    let description = meta.get("description").cloned().unwrap_or_default();

    let prev = idx.checked_sub(1).map(|i| flat[i].clone());
    let next = flat.get(idx + 1).cloned();

    let other_locale = if locale == "en" { "id" } else { "en" };
    let alternate_href = resolve_doc_file(other_locale, slug).map(|_| format!("/{other_locale}/{slug}"));

    Some(DocPage {
        locale: locale.to_string(),
        slug: slug.to_string(),
        title,
        description,
        markdown: body,
        nav,
        prev,
        next,
        alternate_href,
    })
}

pub fn list_blog_posts() -> Vec<BlogSummary> {
    let dir = Path::new(CONTENT_ROOT).join("blog");
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut posts = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let Some(slug) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let (meta, _) = parse_frontmatter(&raw);
        posts.push(BlogSummary {
            slug: slug.to_string(),
            title: meta.get("title").cloned().unwrap_or_else(|| humanize_slug(slug)),
            description: meta.get("description").cloned().unwrap_or_default(),
            date: meta.get("date").cloned().unwrap_or_default(),
            author: meta.get("author").cloned().unwrap_or_else(|| "Kasway Team".to_string()),
            category: meta.get("category").cloned().unwrap_or_else(|| "Product".to_string()),
        });
    }

    posts.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.slug.cmp(&b.slug)));
    posts
}

pub fn load_blog_post(slug: &str) -> Option<BlogPost> {
    if slug.contains('/') || slug.contains('\\') || slug.contains("..") {
        return None;
    }
    let path = Path::new(CONTENT_ROOT).join("blog").join(format!("{slug}.md"));
    let raw = fs::read_to_string(path).ok()?;
    let (meta, body) = parse_frontmatter(&raw);

    Some(BlogPost {
        slug: slug.to_string(),
        title: meta.get("title").cloned().unwrap_or_else(|| humanize_slug(slug)),
        description: meta.get("description").cloned().unwrap_or_default(),
        date: meta.get("date").cloned().unwrap_or_default(),
        author: meta.get("author").cloned().unwrap_or_else(|| "Kasway Team".to_string()),
        category: meta.get("category").cloned().unwrap_or_else(|| "Product".to_string()),
        markdown: body,
    })
}

fn build_doc_nav(locale: &str) -> Vec<DocNavSection> {
    let root = Path::new(CONTENT_ROOT).join(locale);
    let Ok(entries) = fs::read_dir(&root) else {
        return Vec::new();
    };

    let mut dirs: Vec<(u32, String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let (order, clean) = split_order_prefix(name);
        dirs.push((order, clean, path));
    }
    dirs.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let mut sections = Vec::new();
    for (_, section_key, dir_path) in dirs {
        let Ok(files) = fs::read_dir(&dir_path) else {
            continue;
        };
        let mut items_raw: Vec<(u32, String, PathBuf)> = Vec::new();
        for file in files.flatten() {
            let p = file.path();
            if p.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let Some(stem) = p.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if stem == "index" {
                continue;
            }
            let (order, clean) = split_order_prefix(stem);
            items_raw.push((order, clean, p));
        }
        items_raw.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

        let mut items = Vec::new();
        for (_, item_key, p) in items_raw {
            let slug = format!("{section_key}/{item_key}");
            let raw = fs::read_to_string(&p).unwrap_or_default();
            let (meta, _) = parse_frontmatter(&raw);
            let title = meta
                .get("title")
                .cloned()
                .unwrap_or_else(|| humanize_slug(&item_key));
            let description = meta.get("description").cloned();
            items.push(DocNavItem {
                title,
                slug: slug.clone(),
                href: format!("/{locale}/{slug}"),
                description,
            });
        }

        let section_title = {
            let index_path = dir_path.join("index.md");
            fs::read_to_string(index_path)
                .ok()
                .and_then(|raw| parse_frontmatter(&raw).0.get("title").cloned())
                .unwrap_or_else(|| humanize_slug(&section_key))
        };

        if !items.is_empty() {
            sections.push(DocNavSection {
                title: section_title,
                key: section_key,
                items,
            });
        }
    }

    sections
}

fn resolve_doc_file(locale: &str, slug: &str) -> Option<PathBuf> {
    if slug.contains("..") || slug.contains('\\') {
        return None;
    }
    let parts: Vec<&str> = slug.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() != 2 {
        return None;
    }
    let root = Path::new(CONTENT_ROOT).join(locale);
    let section_dir = fs::read_dir(&root).ok()?.flatten().find_map(|entry| {
        let p = entry.path();
        if !p.is_dir() {
            return None;
        }
        let name = p.file_name()?.to_str()?;
        (split_order_prefix(name).1 == parts[0]).then_some(p)
    })?;

    fs::read_dir(&section_dir).ok()?.flatten().find_map(|entry| {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) != Some("md") {
            return None;
        }
        let stem = p.file_stem()?.to_str()?;
        (split_order_prefix(stem).1 == parts[1]).then_some(p)
    })
}

fn split_order_prefix(name: &str) -> (u32, String) {
    if let Some((num, rest)) = name.split_once('.')
        && let Ok(parsed) = num.parse::<u32>()
    {
        return (parsed, rest.to_string());
    }
    (u32::MAX, name.to_string())
}

fn humanize_slug(slug: &str) -> String {
    slug.split('-')
        .filter(|s| !s.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_frontmatter(raw: &str) -> (BTreeMap<String, String>, String) {
    let normalized = raw.replace("\r\n", "\n");
    let mut meta = BTreeMap::new();
    let Some(after_open) = normalized.strip_prefix("---\n") else {
        return (meta, normalized);
    };
    let Some((header, body)) = after_open.split_once("\n---\n") else {
        return (meta, normalized);
    };

    for line in header.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('-') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once(':') {
            let val = value.trim().trim_matches('"').trim_matches('\'').to_string();
            meta.insert(key.trim().to_string(), val);
        }
    }

    (meta, body.trim_start().to_string())
}
