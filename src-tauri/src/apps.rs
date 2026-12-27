//! Finds installed applications and reads what each one can open.

use serde::Serialize;
use std::{
    collections::{BTreeSet, HashSet},
    fs,
    path::{Path, PathBuf},
};

use crate::suggest::{self, Suggestion};

/// This app, never offered for its own menu.
const OWN_ID: &str = "local.rightsmith";

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    /// Bundle identifier, or the path for the few apps that have none.
    pub id: String,
    pub bundle_id: Option<String>,
    pub name: String,
    pub path: String,
    pub category: Option<String>,
    /// Shipped with macOS.
    pub system: bool,
    pub opens: Opens,
    pub suggestion: Option<Suggestion>,
}

/// What an app declares it can open.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Opens {
    pub folders: bool,
    /// Accepts any file, whatever its type.
    pub anything: bool,
    pub types: Vec<String>,
    pub extensions: Vec<String>,
}

impl Opens {
    pub fn files(&self) -> bool {
        self.anything || !self.types.is_empty() || !self.extensions.is_empty()
    }

    fn from_plist(info: &plist::Dictionary) -> Self {
        let mut opens = Self::default();
        let (mut types, mut extensions) = (BTreeSet::new(), BTreeSet::new());
        let documents = info
            .get("CFBundleDocumentTypes")
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_dictionary())
            .filter(|d| string(d, "CFBundleTypeRole").as_deref() != Some("None"));

        for document in documents {
            let declared = strings(document, "LSItemContentTypes");
            // macOS ignores the extension list when content types are present.
            if declared.is_empty() {
                for ext in strings(document, "CFBundleTypeExtensions") {
                    match ext.trim_start_matches('.').to_lowercase().as_str() {
                        "*" => opens.anything = true,
                        "" => {}
                        ext => {
                            extensions.insert(ext.to_owned());
                        }
                    }
                }
            }
            for uti in declared {
                match uti.as_str() {
                    "public.folder" | "public.directory" => opens.folders = true,
                    "public.item" => {
                        opens.folders = true;
                        opens.anything = true;
                    }
                    "public.data" | "public.content" => opens.anything = true,
                    _ => {
                        types.insert(uti);
                    }
                }
            }
        }
        opens.types = types.into_iter().collect();
        opens.extensions = extensions.into_iter().collect();
        opens
    }
}

fn string(dict: &plist::Dictionary, key: &str) -> Option<String> {
    dict.get(key)
        .and_then(|v| v.as_string())
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn strings(dict: &plist::Dictionary, key: &str) -> Vec<String> {
    dict.get(key)
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_string().map(str::to_owned))
        .collect()
}

fn flag(dict: &plist::Dictionary, key: &str) -> bool {
    match dict.get(key) {
        Some(plist::Value::Boolean(b)) => *b,
        Some(plist::Value::String(s)) => matches!(s.as_str(), "1" | "YES" | "true"),
        Some(plist::Value::Integer(i)) => i.as_signed() == Some(1),
        _ => false,
    }
}

pub fn default_roots() -> Vec<PathBuf> {
    let mut roots = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
    ];
    if let Some(home) = std::env::home_dir() {
        roots.push(home.join("Applications"));
    }
    roots
}

pub fn scan(roots: &[PathBuf]) -> Vec<AppInfo> {
    let mut bundles = Vec::new();
    for root in roots {
        collect_bundles(root, 3, &mut bundles);
    }
    let mut seen = HashSet::new();
    let mut apps: Vec<AppInfo> = bundles
        .iter()
        .filter_map(|path| read_app(path))
        .filter(|app| seen.insert(app.id.clone()))
        .collect();
    apps.sort_by_key(|app| app.name.to_lowercase());
    apps
}

fn collect_bundles(dir: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.extension().is_some_and(|ext| ext == "app") {
            found.push(path);
        } else if depth > 1 && path.is_dir() && !path.is_symlink() {
            collect_bundles(&path, depth - 1, found);
        }
    }
}

fn read_app(path: &Path) -> Option<AppInfo> {
    let info = plist::Value::from_file(path.join("Contents/Info.plist")).ok()?;
    let info = info.as_dictionary()?;
    if flag(info, "LSBackgroundOnly") {
        return None;
    }
    let bundle_id = string(info, "CFBundleIdentifier");
    if bundle_id.as_deref() == Some(OWN_ID) {
        return None;
    }
    let path_string = path.to_str()?.to_owned();
    let mut app = AppInfo {
        id: bundle_id.clone().unwrap_or_else(|| path_string.clone()),
        name: path.file_stem()?.to_str()?.to_owned(),
        category: string(info, "LSApplicationCategoryType"),
        system: path.starts_with("/System"),
        opens: Opens::from_plist(info),
        path: path_string,
        bundle_id,
        suggestion: None,
    };
    app.suggestion = suggest::suggest(&app);
    Some(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_app(root: &Path, name: &str, body: &str) {
        let contents = root.join(name).join("Contents");
        fs::create_dir_all(&contents).unwrap();
        let xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict>{body}</dict></plist>"#
        );
        fs::write(contents.join("Info.plist"), xml).unwrap();
    }

    #[test]
    fn finds_nested_apps_once_and_skips_background_and_broken_ones() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let id = |id: &str| format!("<key>CFBundleIdentifier</key><string>{id}</string>");
        write_app(root, "Zed.app", &id("test.zed"));
        write_app(root, "Tools/alpha.app", &id("test.alpha"));
        write_app(root, "Tools/copy of alpha.app", &id("test.alpha"));
        write_app(root, "Zed.app/Contents/Helper.app", &id("test.helper"));
        write_app(root, "Agent.app", &format!("{}<key>LSBackgroundOnly</key><true/>", id("test.agent")));
        write_app(root, "Own.app", &id(OWN_ID));
        write_app(root, "No Id.app", "");
        fs::create_dir_all(root.join("Broken.app")).unwrap();

        let apps = scan(&[root.to_path_buf(), root.join("missing")]);
        let ids: Vec<_> = apps.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids.len(), 3, "{ids:?}");
        assert!(ids.contains(&"test.zed") && ids.contains(&"test.alpha"));
        assert!(apps.iter().any(|a| a.name == "No Id" && a.id == a.path));
    }

    #[test]
    fn reads_document_types() {
        let dir = tempfile::tempdir().unwrap();
        write_app(
            dir.path(),
            "E.app",
            r#"<key>CFBundleDocumentTypes</key><array>
              <dict><key>LSItemContentTypes</key><array><string>public.folder</string><string>public.png</string></array>
                    <key>CFBundleTypeExtensions</key><array><string>ignored</string></array></dict>
              <dict><key>CFBundleTypeExtensions</key><array><string>TXT</string><string>.md</string></array></dict>
              <dict><key>CFBundleTypeRole</key><string>None</string>
                    <key>CFBundleTypeExtensions</key><array><string>nope</string></array></dict>
            </array>"#,
        );
        let opens = scan(&[dir.path().to_path_buf()]).remove(0).opens;
        assert!(opens.folders && !opens.anything);
        assert_eq!(opens.types, ["public.png"]);
        assert_eq!(opens.extensions, ["md", "txt"]);
    }
}
