//! Decides which installed apps are worth offering for the right-click menu, and where.

use serde::{Deserialize, Serialize};

use crate::apps::AppInfo;

/// Where in Finder a menu item appears.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Contexts {
    /// The empty space of a folder window.
    pub background: bool,
    pub folders: bool,
    pub files: bool,
}

impl Contexts {
    pub const FOLDERS: Self = Self { background: true, folders: true, files: false };
    pub const FILES: Self = Self { background: false, folders: false, files: true };
    pub const ALL: Self = Self { background: true, folders: true, files: true };

    pub fn any(self) -> bool {
        self.background || self.folders || self.files
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Suggestion {
    pub reason: String,
    pub contexts: Contexts,
    /// Higher is listed first.
    pub score: u8,
}

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Terminal,
    Editor,
    Git,
    Archive,
    Files(&'static str),
}

fn role(bundle_id: &str) -> Option<Role> {
    use Role::*;
    Some(match bundle_id {
        "com.apple.Terminal" | "com.googlecode.iterm2" | "com.mitchellh.ghostty"
        | "dev.warp.Warp-Stable" | "net.kovidgoyal.kitty" | "org.alacritty"
        | "com.github.wez.wezterm" | "co.zeit.hyper" | "org.tabby" => Terminal,

        "com.microsoft.VSCode" | "com.microsoft.VSCodeInsiders" | "com.vscodium"
        | "com.todesktop.230313mzl4w4u92" | "com.google.antigravity-ide"
        | "com.exafunction.windsurf" | "dev.zed.Zed" | "com.sublimetext.4"
        | "com.sublimetext.3" | "com.barebones.bbedit" | "com.macromates.TextMate"
        | "com.panic.Nova" | "org.vim.MacVim" | "com.coteditor.CotEditor" => Editor,
        id if id.starts_with("com.jetbrains.") => Editor,

        "com.github.GitHubClient" | "com.fournova.Tower3" | "com.DanPristupov.Fork"
        | "com.torusknot.SourceTreeNotMAS" | "com.axosoft.gitkraken" | "com.sublimemerge" => Git,

        "com.macpaw.site.theunarchiver" | "com.aone.keka" | "com.betterzip.BetterZip" => Archive,

        "com.apple.Preview" => Files("Views images and PDFs"),
        "com.apple.TextEdit" => Files("Opens text files in a simple editor"),
        "com.colliderli.iina" | "org.videolan.vlc" => Files("Plays video and audio files"),
        "org.localsend.localsendApp" => Files("Sends files to nearby devices"),
        _ => return None,
    })
}

/// Terminals must only ever be handed folders: they would run some files as scripts.
pub fn is_terminal(bundle_id: Option<&str>) -> bool {
    bundle_id.and_then(role) == Some(Role::Terminal)
}

/// Code editors open any file, though they only declare the types they know.
pub fn is_editor(bundle_id: Option<&str>) -> bool {
    bundle_id.and_then(role) == Some(Role::Editor)
}

/// These terminals start in the home folder: they ignore a folder they are asked to open.
fn ignores_folders(bundle_id: &str) -> bool {
    matches!(
        bundle_id,
        "org.alacritty" | "net.kovidgoyal.kitty" | "com.github.wez.wezterm" | "co.zeit.hyper" | "org.tabby"
    )
}

pub fn suggest(app: &AppInfo) -> Option<Suggestion> {
    let make = |reason: &str, contexts, score| {
        Some(Suggestion { reason: reason.to_owned(), contexts, score })
    };
    if let Some(id) = app.bundle_id.as_deref() {
        match role(id) {
            Some(Role::Terminal) if ignores_folders(id) => return None,
            Some(Role::Terminal) => {
                return make("Opens a terminal in the folder you’re in", Contexts::FOLDERS, 100)
            }
            Some(Role::Editor) => {
                return make("Opens files and whole folders as projects", Contexts::ALL, 90)
            }
            Some(Role::Git) => return make("Opens the folder’s Git repository", Contexts::FOLDERS, 80),
            Some(Role::Archive) => return make("Extracts archives", Contexts::FILES, 70),
            Some(Role::Files(reason)) => return make(reason, Contexts::FILES, 60),
            None => {}
        }
    }
    // macOS lists dozens of its own apps; only the ones named above are useful here.
    if app.system {
        return None;
    }
    if app.opens.folders {
        let contexts = Contexts { files: app.opens.files(), ..Contexts::FOLDERS };
        return make("Opens folders", contexts, 50);
    }
    let kinds = app.opens.types.len() + app.opens.extensions.len();
    match kinds {
        _ if app.opens.anything => make("Opens any kind of file", Contexts::FILES, 40),
        0 => None,
        1 => make("Opens 1 file type", Contexts::FILES, 20),
        n => make(&format!("Opens {n} file types"), Contexts::FILES, 30),
    }
}

/// Where an app the user picked by hand should appear.
pub fn contexts_for(app: &AppInfo) -> Contexts {
    if is_terminal(app.bundle_id.as_deref()) {
        return Contexts::FOLDERS;
    }
    if let Some(suggestion) = &app.suggestion {
        return suggestion.contexts;
    }
    let contexts = Contexts {
        background: app.opens.folders,
        folders: app.opens.folders,
        files: app.opens.files(),
    };
    if contexts.any() { contexts } else { Contexts::ALL }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::Opens;

    fn app(id: &str, system: bool, opens: Opens) -> AppInfo {
        AppInfo { bundle_id: Some(id.into()), system, opens, ..Default::default() }
    }

    #[test]
    fn known_apps_get_a_specific_place() {
        let terminal = suggest(&app("com.apple.Terminal", true, Opens::default())).unwrap();
        assert_eq!(terminal.contexts, Contexts::FOLDERS);
        let code = suggest(&app("com.microsoft.VSCode", false, Opens::default())).unwrap();
        assert_eq!(code.contexts, Contexts::ALL);
        assert!(terminal.score > code.score);
    }

    #[test]
    fn unknown_apps_are_judged_by_what_they_open() {
        let folders = Opens { folders: true, ..Default::default() };
        assert_eq!(suggest(&app("x.y", false, folders.clone())).unwrap().contexts, Contexts::FOLDERS);
        assert_eq!(suggest(&app("x.y", true, folders)), None, "other system apps are noise");
        assert_eq!(suggest(&app("x.y", false, Opens::default())), None);
        let png = Opens { types: vec!["public.png".into()], ..Default::default() };
        assert_eq!(suggest(&app("x.y", false, png)).unwrap().reason, "Opens 1 file type");
    }

    #[test]
    fn terminals_that_ignore_folders_are_not_suggested_but_stay_terminals() {
        assert_eq!(suggest(&app("org.alacritty", false, Opens::default())), None);
        assert!(is_terminal(Some("org.alacritty")));
        assert_eq!(contexts_for(&app("org.alacritty", false, Opens::default())), Contexts::FOLDERS);
    }

    #[test]
    fn a_hand_picked_app_always_appears_somewhere() {
        assert!(contexts_for(&app("x.y", false, Opens::default())).any());
    }
}
