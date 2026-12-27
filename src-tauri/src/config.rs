//! The user's menu, saved as a JSON file that the Finder extension reads.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

use crate::{
    apps::AppInfo,
    suggest::{self, Contexts},
};

pub const FILE_NAME: &str = "menu.json";
const DEFAULT_NEW_FILE: &str = "untitled.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    /// Open the clicked files or folder with the item's app.
    OpenApp,
    NewFile,
    CopyPath,
    CopyName,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuItem {
    pub id: String,
    pub action: Action,
    pub label: String,
    #[serde(default)]
    pub contexts: Contexts,
    #[serde(default)]
    pub bundle_id: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    /// Terminals are only ever given folders.
    #[serde(default)]
    pub terminal: bool,
    /// For files: only show the item when the app says it can open them.
    #[serde(default)]
    pub only_matching: bool,
    #[serde(default)]
    pub types: Vec<String>,
    #[serde(default)]
    pub extensions: Vec<String>,
    #[serde(default)]
    pub file_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub enabled: bool,
    /// Put every item inside one submenu.
    pub grouped: bool,
    pub show_icons: bool,
    pub items: Vec<MenuItem>,
}

impl Default for Config {
    fn default() -> Self {
        Self { enabled: true, grouped: false, show_icons: true, items: Vec::new() }
    }
}

impl MenuItem {
    pub fn for_app(app: &AppInfo) -> Self {
        let id = app.bundle_id.as_deref();
        let terminal = suggest::is_terminal(id);
        let editor = suggest::is_editor(id);
        let known_types = !app.opens.types.is_empty() || !app.opens.extensions.is_empty();
        Self {
            id: format!("app:{}", app.id),
            action: Action::OpenApp,
            label: if terminal { format!("Open in {}", app.name) } else { format!("Open with {}", app.name) },
            contexts: suggest::contexts_for(app),
            bundle_id: app.bundle_id.clone(),
            path: Some(app.path.clone()),
            terminal,
            only_matching: known_types && !editor && !terminal && !app.opens.anything,
            types: app.opens.types.clone(),
            extensions: app.opens.extensions.clone(),
            file_name: None,
        }
    }

    pub fn for_action(action: Action) -> Option<Self> {
        let (id, label, contexts) = match action {
            Action::OpenApp => return None,
            Action::NewFile => ("newFile", "New File", Contexts::FOLDERS),
            Action::CopyPath => ("copyPath", "Copy Path", Contexts::ALL),
            Action::CopyName => (
                "copyName",
                "Copy Name",
                Contexts { background: false, folders: true, files: true },
            ),
        };
        Some(Self {
            id: format!("action:{id}"),
            action,
            label: label.to_owned(),
            contexts,
            bundle_id: None,
            path: None,
            terminal: false,
            only_matching: false,
            types: Vec::new(),
            extensions: Vec::new(),
            file_name: (action == Action::NewFile).then(|| DEFAULT_NEW_FILE.to_owned()),
        })
    }
}

impl Config {
    /// A missing file is a fresh start. A damaged one is kept beside the new one.
    pub fn load(dir: &Path) -> Self {
        let path = dir.join(FILE_NAME);
        let Ok(text) = fs::read_to_string(&path) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|_| {
            let _ = fs::rename(&path, dir.join("menu.damaged.json"));
            Self::default()
        })
    }

    /// Replaces the file in one step, so Finder never reads a half-written menu.
    pub fn save(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let temporary = dir.join(".menu.json.tmp");
        fs::write(&temporary, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temporary, dir.join(FILE_NAME))
    }

    pub fn add(&mut self, item: MenuItem) {
        if !self.items.iter().any(|existing| existing.id == item.id) {
            self.items.push(item);
        }
    }

    /// Checks a menu edited in the window before it is saved.
    pub fn validate(&mut self) -> Result<(), String> {
        for item in &mut self.items {
            item.label = item.label.trim().to_owned();
            if item.label.is_empty() {
                return Err("Every menu item needs a name.".into());
            }
            if item.action == Action::NewFile {
                let name = item.file_name.as_deref().unwrap_or(DEFAULT_NEW_FILE).trim().to_owned();
                if name.is_empty() || name.starts_with('.') || name.contains(['/', ':', '\0']) {
                    return Err("A file name can’t be empty, start with a dot, or contain / or :".into());
                }
                item.file_name = Some(name);
            }
            // Derived here rather than trusted from the window.
            item.terminal = suggest::is_terminal(item.bundle_id.as_deref());
            if item.terminal {
                item.contexts.files = false;
            }
        }
        Ok(())
    }

    /// Follows apps that moved or changed what they open since the last scan.
    pub fn refresh(&mut self, apps: &[AppInfo]) -> bool {
        let before = self.clone();
        for item in self.items.iter_mut().filter(|item| item.action == Action::OpenApp) {
            if let Some(app) = apps.iter().find(|app| item.id == format!("app:{}", app.id)) {
                item.path = Some(app.path.clone());
                item.types = app.opens.types.clone();
                item.extensions = app.opens.extensions.clone();
            }
        }
        *self != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::Opens;

    fn app(id: &str) -> AppInfo {
        AppInfo {
            id: id.into(),
            bundle_id: Some(id.into()),
            name: "Demo".into(),
            path: "/Applications/Demo.app".into(),
            opens: Opens { types: vec!["public.png".into()], ..Default::default() },
            ..Default::default()
        }
    }

    #[test]
    fn saves_and_loads_the_same_menu() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        config.add(MenuItem::for_app(&app("x.demo")));
        config.add(MenuItem::for_action(Action::NewFile).unwrap());
        config.save(dir.path()).unwrap();
        assert_eq!(Config::load(dir.path()), config);
    }

    #[test]
    fn a_damaged_file_is_kept_and_replaced() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(FILE_NAME), "{ nope").unwrap();
        assert_eq!(Config::load(dir.path()), Config::default());
        assert!(dir.path().join("menu.damaged.json").exists());
    }

    #[test]
    fn an_app_is_added_only_once() {
        let mut config = Config::default();
        config.add(MenuItem::for_app(&app("x.demo")));
        config.add(MenuItem::for_app(&app("x.demo")));
        assert_eq!(config.items.len(), 1);
    }

    #[test]
    fn terminals_can_never_be_given_files() {
        let mut config = Config::default();
        let mut item = MenuItem::for_app(&app("com.apple.Terminal"));
        item.contexts.files = true;
        item.terminal = false;
        config.add(item);
        config.validate().unwrap();
        assert!(config.items[0].terminal && !config.items[0].contexts.files);
    }

    #[test]
    fn rejects_unusable_names() {
        for bad in ["", " ", "../x", "a/b", ".hidden", "a:b"] {
            let mut config = Config::default();
            let mut item = MenuItem::for_action(Action::NewFile).unwrap();
            item.file_name = Some(bad.into());
            config.add(item);
            assert!(config.validate().is_err(), "{bad:?} was accepted");
        }
        let mut config = Config::default();
        let mut item = MenuItem::for_action(Action::CopyPath).unwrap();
        item.label = "  ".into();
        config.add(item);
        assert!(config.validate().is_err());
    }

    #[test]
    fn refresh_follows_a_moved_app() {
        let mut config = Config::default();
        config.add(MenuItem::for_app(&app("x.demo")));
        let mut moved = app("x.demo");
        moved.path = "/Users/me/Applications/Demo.app".into();
        assert!(config.refresh(std::slice::from_ref(&moved)));
        assert_eq!(config.items[0].path.as_deref(), Some(moved.path.as_str()));
        assert!(!config.refresh(&[moved]));
    }
}
