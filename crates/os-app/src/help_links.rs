// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The pages Lemon Studio opens in the default web browser (Lemon Studio's design): HELP's entries, the toolbar's Help
//! button, the About page's buttons and a plugin's Help. They go to the website's wiki, with what the website leaves
//! out on GitHub: the releases (the site has no changelog of its own and links to them too), bug reports and the
//! source code. Diagnostics writes a report instead (`crate::diagnostics`).

pub const WEBSITE_URL: &str = "https://getlemonstudio.app/";
pub const HELP_INDEX_URL: &str = "https://getlemonstudio.app/wiki/";
pub const SHORTCUTS_URL: &str = "https://getlemonstudio.app/wiki/reference/keyboard-shortcuts/";
pub const TROUBLESHOOTING_URL: &str = "https://getlemonstudio.app/wiki/reference/troubleshooting/";
pub const WHATS_NEW_URL: &str = "https://github.com/ItsAlphaNeon/Lemon-Studio/releases";
pub const REPORT_BUG_URL: &str = "https://github.com/ItsAlphaNeon/Lemon-Studio/issues/new/choose";
pub const SOURCE_CODE_URL: &str = "https://github.com/ItsAlphaNeon/Lemon-Studio";

/// HELP ▸ Tutorials ▸, as (entry, page): the wiki's pages for starting out, in the order it gives them.
pub const TUTORIALS: [(&str, &str); 5] = [
    ("Start here", "https://getlemonstudio.app/wiki/getting-started/"),
    ("Set up your audio", "https://getlemonstudio.app/wiki/getting-started/audio-setup/"),
    ("A tour of the window", "https://getlemonstudio.app/wiki/getting-started/tour/"),
    ("Your first song", "https://getlemonstudio.app/wiki/getting-started/first-song/"),
    ("Command-line rendering", "https://getlemonstudio.app/wiki/reference/command-line-rendering/"),
];

/// The wiki's overview of Lemon Studio's own plugins.
pub const PLUGINS_URL: &str = "https://getlemonstudio.app/wiki/plugins/";

/// The wiki's page on each of Lemon Studio's own plugins that can sit in a mixer slot, as (plugin, page under
/// `PLUGINS_URL`).
const PLUGIN_PAGES: [(&str, &str); 28] = [
    ("Lemon Sampler", "instruments/lemon-sampler"),
    ("Lemon Trio", "instruments/lemon-trio"),
    ("Citrus", "instruments/citrus"),
    ("Smith", "instruments/smith"),
    ("Lemon Slicer", "instruments/lemon-slicer"),
    ("Lemon Drum Sampler", "instruments/lemon-drum-sampler"),
    ("Lemon Parametric EQ", "effects/lemon-parametric-eq"),
    ("Pulp Filter", "effects/pulp-filter"),
    ("Press", "effects/press"),
    ("Lemon Limiter", "effects/lemon-limiter"),
    ("Lemon Reverb", "effects/lemon-reverb"),
    ("Lemon Delay", "effects/lemon-delay"),
    ("Lemon Soft Clipper", "effects/lemon-soft-clipper"),
    ("Lemon Fast Distortion", "effects/lemon-fast-distortion"),
    ("Lemon Balance", "effects/lemon-balance"),
    ("Lemon Stereo Enhancer", "effects/lemon-stereo-enhancer"),
    ("Lemon Transient Processor", "effects/lemon-transient-processor"),
    ("Lemon Chorus", "effects/lemon-chorus"),
    ("Lemon Stereo Shaper", "effects/lemon-stereo-shaper"),
    ("Lemon Filter", "effects/lemon-filter"),
    ("Lemon Flanger", "effects/lemon-flanger"),
    ("Lemon Phaser", "effects/lemon-phaser"),
    ("Lemon Vocoder", "effects/lemon-vocoder"),
    ("Lemon Drop", "effects/lemon-drop"),
    ("Lemon Peak Controller", "controllers/lemon-peak-controller"),
    ("Lemon Formula Controller", "controllers/lemon-formula-controller"),
    ("Tesla", "tools/tesla"),
    ("Lemon Container", "tools/lemon-container"),
];

/// A plugin menu's Help for Lemon Studio's own plugin `name`: its page in the wiki, or the wiki's overview of them if
/// it has none.
pub fn plugin_page(name: &str) -> String {
    match PLUGIN_PAGES.iter().find(|&&(plugin, _)| plugin == name) {
        Some((_, page)) => format!("{PLUGINS_URL}{page}/"),
        None => PLUGINS_URL.to_owned(),
    }
}

/// HELP ▸ Tutorials ▸'s entries.
pub fn tutorial_items() -> Vec<crate::playlist::PItem> {
    TUTORIALS.iter().map(|&(label, url)| crate::playlist::PItem::new(label, crate::playlist::Cmd::Web(url))).collect()
}

/// The browser editor reads its own help without leaving the song.
#[cfg(any(test, target_arch = "wasm32"))]
fn browser_topic(url: &str) -> Option<(&'static str, &'static str)> {
    match url {
        HELP_INDEX_URL => return Some(("Lemon Studio help", "Build a pattern in the Channel Rack, arrange patterns in the Playlist and adjust their levels in the Mixer. Open Tutorials for a first song, or Keyboard shortcuts to find a command.")),
        TROUBLESHOOTING_URL => return Some(("Troubleshooting", "For silent playback, start the transport, check the channel and Master levels in the Mixer, and check that the browser tab can play audio. Use Help > Diagnostics to inspect the project and audio settings.")),
        PLUGINS_URL => return Some(("Plugins", "Add instruments to the Channel Rack and effects to slots on a Mixer track. Click a slot to open its editor. Start playback to hear your changes.")),
        _ => {}
    }
    const TUTORIAL_TEXT: [&str; TUTORIALS.len()] = [
        "Click steps in a Channel Rack instrument row to add hits. Click an active step again to clear it. Start and stop playback with Space.",
        "Start playback with Space. Open the Mixer and check the Master meter. Use the Master fader to adjust the output level and your system output selector to choose the speakers or headphones.",
        "The Channel Rack holds instruments and steps. The Piano Roll edits note pitches and lengths. The Playlist arranges clips and patterns over time. The Mixer controls track levels and effects.",
        "In the Channel Rack, turn on steps 1, 5 and 9 in the Lemon Sampler row. Play the pattern to hear the beat. Save the song from the File menu and reopen it to continue editing.",
        "The desktop command is lemonstudio --render <project.flp> <out.wav>. The optional --rate HZ and --seconds S arguments set the sample rate and duration. In the browser, use File > Export for audio output.",
    ];
    if let Some((i, &(title, _))) = TUTORIALS.iter().enumerate().find(|(_, (_, page))| *page == url) {
        return Some((title, TUTORIAL_TEXT[i]));
    }
    let slug = url.strip_prefix(PLUGINS_URL)?.trim_end_matches('/');
    let &(name, _) = PLUGIN_PAGES.iter().find(|(_, page)| *page == slug)?;
    let body = match slug.split('/').next()? {
        "instruments" => "Select this instrument in the Channel Rack and open its editor. Enter notes in the Piano Roll or add steps, then play the pattern while adjusting the instrument.",
        "effects" => "Choose this effect in a Mixer track slot and route a playing channel to the track. Click the slot to edit the effect. Toggle the slot to compare the processed and original sound.",
        "controllers" => "Insert the controller in a Mixer track slot and open its editor. Use Link to controller on a destination parameter to choose its internal control signal.",
        _ => "Open the plugin from its Mixer slot. Use its editor to organize the instruments, effects or controls it contains. Save the song to keep the plugin settings.",
    };
    Some((name, body))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(module = "/web/workspace.mjs")]
extern "C" {
    fn show_browser_help(title: &str, body: &str);
}

/// Opens `url` in the default web browser (tests: nothing).
pub fn open(url: &str) {
    if cfg!(test) {
        return;
    }
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

impl crate::app::App {
    /// Opens `url` in the default web browser, the hint bar saying so.
    pub(crate) fn open_web(&mut self, url: &str) {
        self.state.message = Some(self.help_message(url));
    }

    pub(crate) fn help_message(&mut self, url: &str) -> String {
        #[cfg(target_arch = "wasm32")]
        {
            if url == SHORTCUTS_URL {
                self.open_shortcuts();
                return "Keyboard shortcuts".to_owned();
            }
            if let Some((title, body)) = browser_topic(url) {
                show_browser_help(title, body);
                return title.to_owned();
            }
        }
        open(url);
        format!("Opening {url}")
    }
}

#[cfg(test)]
mod tests {
    use crate::views::menus::{item_at, works, HELP_ABOUT, HELP_MENU};

    #[test]
    fn browser_reference_covers_every_tutorial_and_builtin() {
        for (name, url) in super::TUTORIALS {
            assert!(matches!(super::browser_topic(url), Some((title, text)) if title == name && !text.is_empty()));
        }
        for (name, _) in super::PLUGIN_PAGES {
            assert!(matches!(super::browser_topic(&super::plugin_page(name)), Some((title, _)) if title == name));
        }
        assert!(super::browser_topic(super::WEBSITE_URL).is_none());
    }

    /// HELP's entries that go online work and open their pages.
    #[test]
    fn help_entries_open_their_pages() {
        let mut app = crate::app::App::new(None);
        let at = |label: &str| (0..20).find(|&i| item_at(HELP_MENU, i).is_some_and(|it| it.label == label)).unwrap();
        for (label, url) in [
            ("Help index", super::HELP_INDEX_URL),
            ("Keyboard shortcuts", super::SHORTCUTS_URL),
            ("Troubleshooting", super::TROUBLESHOOTING_URL),
            ("Report a bug", super::REPORT_BUG_URL),
            ("What's new", super::WHATS_NEW_URL),
            ("Lemon Studio website", super::WEBSITE_URL),
        ] {
            assert!(works(HELP_MENU, item_at(HELP_MENU, at(label)).unwrap()));
            app.menu_item(HELP_MENU, at(label));
            assert_eq!(app.state.message.as_deref(), Some(format!("Opening {url}").as_str()));
        }
    }

    /// Help goes to the website: the wiki is what Help index, the tutorials and a plugin's Help open.
    #[test]
    fn help_goes_to_the_website() {
        let pages = [super::HELP_INDEX_URL, super::SHORTCUTS_URL, super::TROUBLESHOOTING_URL, super::PLUGINS_URL];
        for url in pages.into_iter().chain(super::TUTORIALS.map(|(_, url)| url)) {
            assert!(url.starts_with("https://getlemonstudio.app/wiki/"), "{url}");
        }
    }

    /// Tutorials ▸ works: its submenu lists the wiki's pages for starting out, each opening its page.
    #[test]
    fn tutorials_open_their_pages() {
        use crate::views::menus::submenu;
        let mut app = crate::app::App::new(None);
        let at = (0..20).find(|&i| item_at(HELP_MENU, i).is_some_and(|it| it.label == "Tutorials")).unwrap();
        assert!(works(HELP_MENU, item_at(HELP_MENU, at).unwrap()));
        let items = submenu(HELP_MENU, "Tutorials").unwrap()(&app.state);
        let labels: Vec<&str> = items.iter().map(|i| i.label.as_ref()).collect();
        assert_eq!(labels, ["Start here", "Set up your audio", "A tour of the window", "Your first song", "Command-line rendering"]);
        crate::playlist::run(&mut app, items[0].cmd.clone());
        assert_eq!(app.state.message.as_deref(), Some(format!("Opening {}", super::TUTORIALS[0].1).as_str()));
    }

    /// About... opens the settings window on its About page, however it's reached.
    #[test]
    fn about_opens_the_about_page() {
        use crate::views::settings::{ABOUT, TABS};
        let mut app = crate::app::App::new(None);
        assert_eq!(TABS[ABOUT].0, "About");
        assert!(works(HELP_MENU, item_at(HELP_MENU, HELP_ABOUT).unwrap()));
        app.menu_item(HELP_MENU, HELP_ABOUT);
        assert!(app.state.settings.open);
        assert_eq!(app.state.settings.tab, ABOUT);
    }

    /// The About page's buttons open the project's pages.
    #[test]
    fn about_page_buttons_open_the_project_pages() {
        use crate::views::settings::{SAct, SOURCE_CODE, WEBSITE, WIKI};
        let mut app = crate::app::App::new(None);
        for (label, url) in [(WEBSITE, super::WEBSITE_URL), (WIKI, super::HELP_INDEX_URL), (SOURCE_CODE, super::SOURCE_CODE_URL)] {
            app.settings_act(SAct::Button(label));
            assert_eq!(app.state.message.as_deref(), Some(format!("Opening {url}").as_str()));
        }
    }

    /// Every plugin built into Lemon Studio has its page in the wiki; any other name gets the overview.
    #[test]
    fn built_in_plugins_have_their_pages() {
        for a in crate::plugins::builtin().iter().chain(&crate::plugins::builtin_effects()) {
            assert_ne!(super::plugin_page(&a.desc.name), super::PLUGINS_URL, "{}", a.desc.name);
        }
        assert_eq!(super::plugin_page(crate::container::CONTAINER), "https://getlemonstudio.app/wiki/plugins/tools/lemon-container/");
        assert_eq!(super::plugin_page("Not a plugin"), super::PLUGINS_URL);
    }
}
