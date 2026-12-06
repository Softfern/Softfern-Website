//! Documentation metadata.
//!
//! Documentation is static Markdown in `content/docs`, rendered by the website.
//! The same files are embedded into the API binary at compile time so the
//! metadata endpoints always describe exactly the content that was deployed,
//! without a database copy that could drift.
//!
//! Layout:
//!
//! ```text
//! content/docs/<category>/_category.json   {"title": "Getting Started", "order": 1}
//! content/docs/<category>/<page>.md        front matter: title, description, order
//! ```

use include_dir::{Dir, include_dir};
use serde::Deserialize;

use crate::models::{DocCategory, DocPage};

static DOCS_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../content/docs");

/// Errors produced while indexing documentation.
#[derive(Debug, thiserror::Error)]
pub enum DocsError {
    /// A page or category file is malformed.
    #[error("{path}: {reason}")]
    Invalid {
        /// File path.
        path: String,
        /// Problem description.
        reason: String,
    },
}

#[derive(Deserialize)]
struct CategoryMeta {
    title: String,
    order: i32,
}

/// An in-memory index of documentation categories and pages.
#[derive(Debug, Clone, Default)]
pub struct DocsIndex {
    /// Categories sorted by order.
    pub categories: Vec<DocCategory>,
    /// Pages sorted by category order, then page order.
    pub pages: Vec<DocPage>,
}

impl DocsIndex {
    /// Builds the index from the embedded documentation.
    pub fn embedded(site_url: &str) -> Result<Self, DocsError> {
        Self::from_dir(&DOCS_DIR, site_url)
    }

    fn from_dir(root: &Dir<'_>, site_url: &str) -> Result<Self, DocsError> {
        let mut categories = Vec::new();
        let mut pages = Vec::new();

        for category_dir in root.dirs() {
            let slug = category_dir
                .path()
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_owned();
            let meta_path = category_dir.path().join("_category.json");
            let meta_file =
                category_dir
                    .get_file(&meta_path)
                    .ok_or_else(|| DocsError::Invalid {
                        path: category_dir.path().display().to_string(),
                        reason: "missing _category.json".into(),
                    })?;
            let meta: CategoryMeta =
                serde_json::from_slice(meta_file.contents()).map_err(|e| DocsError::Invalid {
                    path: meta_path.display().to_string(),
                    reason: e.to_string(),
                })?;

            let mut count = 0;
            for file in category_dir.files() {
                let path = file.path();
                if path.extension().and_then(|e| e.to_str()) != Some("md") {
                    continue;
                }
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default();
                let text = file.contents_utf8().ok_or_else(|| DocsError::Invalid {
                    path: path.display().to_string(),
                    reason: "not valid UTF-8".into(),
                })?;
                let front = parse_front_matter(text).map_err(|reason| DocsError::Invalid {
                    path: path.display().to_string(),
                    reason,
                })?;
                let page_slug = format!("{slug}/{stem}");
                pages.push((
                    meta.order,
                    DocPage {
                        url: format!("{site_url}/docs/{page_slug}"),
                        slug: page_slug,
                        title: front.title,
                        description: front.description,
                        category: slug.clone(),
                        order: front.order,
                    },
                ));
                count += 1;
            }

            categories.push(DocCategory {
                slug,
                title: meta.title,
                order: meta.order,
                page_count: count,
            });
        }

        categories.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.slug.cmp(&b.slug)));
        pages.sort_by(|(ca, a), (cb, b)| {
            ca.cmp(cb)
                .then(a.order.cmp(&b.order))
                .then_with(|| a.slug.cmp(&b.slug))
        });

        Ok(Self {
            categories,
            pages: pages.into_iter().map(|(_, page)| page).collect(),
        })
    }
}

/// Front matter fields used by the documentation system.
#[derive(Debug, PartialEq, Eq)]
pub struct FrontMatter {
    /// Page title.
    pub title: String,
    /// Page description.
    pub description: String,
    /// Sort order within the category.
    pub order: i32,
}

/// Parses the simple `key: value` front matter used by documentation pages.
pub fn parse_front_matter(text: &str) -> Result<FrontMatter, String> {
    let text = text.trim_start_matches('\u{feff}');
    let rest = text.strip_prefix("---").ok_or("missing front matter")?;
    let end = rest.find("\n---").ok_or("unterminated front matter")?;
    let block = &rest[..end];

    let (mut title, mut description, mut order) = (None, None, 0);
    for line in block.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = unquote(value.trim());
        match key.trim() {
            "title" => title = Some(value),
            "description" => description = Some(value),
            "order" => {
                order = value
                    .parse()
                    .map_err(|_| format!("order '{value}' is not an integer"))?
            }
            _ => {}
        }
    }
    Ok(FrontMatter {
        title: title.filter(|t| !t.is_empty()).ok_or("missing title")?,
        description: description.unwrap_or_default(),
        order,
    })
}

fn unquote(value: &str) -> String {
    let stripped = value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')));
    stripped.unwrap_or(value).replace("\\\"", "\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_front_matter() {
        let fm = parse_front_matter(
            "---\ntitle: \"Hello: world\"\ndescription: A page\norder: 3\n---\n# Body",
        )
        .unwrap();
        assert_eq!(
            fm,
            FrontMatter {
                title: "Hello: world".into(),
                description: "A page".into(),
                order: 3
            }
        );
    }

    #[test]
    fn rejects_missing_title() {
        assert!(parse_front_matter("---\ndescription: x\n---\n").is_err());
        assert!(parse_front_matter("# no front matter").is_err());
    }

    #[test]
    fn embedded_docs_are_valid() {
        let index = DocsIndex::embedded("https://softfern.sumox.net")
            .expect("documentation must index cleanly");
        assert!(!index.categories.is_empty());
        assert!(!index.pages.is_empty());
        assert!(
            index
                .pages
                .iter()
                .all(|p| p.url.starts_with("https://softfern.sumox.net/docs/"))
        );
        let total: usize = index.categories.iter().map(|c| c.page_count).sum();
        assert_eq!(total, index.pages.len());
    }
}
