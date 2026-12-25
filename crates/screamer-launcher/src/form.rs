//! What the settings window shows and saves, kept apart from `egui` drawing
//! so it can be unit-tested on any host without a display server.

use std::path::PathBuf;

pub use rea_launcher::display::STEAM_DECK_SCREEN;
use rea_launcher::display::landscape;

use crate::config::{self, RendererChoice, Scaler, Settings, TextureFilter};
use crate::edition::Game;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Picture {
    pub renderer: RendererChoice,
    pub resolution: Option<(u32, u32)>,
    pub fullscreen: bool,
    pub widescreen: bool,
    pub extended_draw_distance: bool,
    pub texture_filter: TextureFilter,
    pub frame_generation: bool,
    pub vsync: bool,
}

impl Picture {
    pub const ORIGINAL: Picture = Picture {
        renderer: RendererChoice::Auto,
        resolution: None,
        fullscreen: false,
        widescreen: false,
        extended_draw_distance: false,
        texture_filter: TextureFilter::Original,
        frame_generation: false,
        vsync: true,
    };

    pub fn enhanced(_screen: Option<(u32, u32)>) -> Picture {
        Picture {
            renderer: RendererChoice::Auto,
            resolution: Some((1920, 1080)),
            fullscreen: false,
            widescreen: true,
            extended_draw_distance: true,
            // The games render low-resolution pixel art and pre-filtered textures.
            // Nearest-neighbour output keeps that artwork crisp and avoids putting the
            // comparatively expensive FSR shader on the default presentation path.
            texture_filter: TextureFilter::Sharp,
            frame_generation: false,
            vsync: true,
        }
    }

    pub const STEAM_DECK: Picture = Picture {
        renderer: RendererChoice::Auto,
        resolution: Some(STEAM_DECK_SCREEN),
        fullscreen: false,
        widescreen: true,
        extended_draw_distance: true,
        texture_filter: TextureFilter::Sharp,
        frame_generation: false,
        vsync: true,
    };
}

pub fn recommended(screen: Option<(u32, u32)>) -> Look {
    if screen.and_then(landscape) == Some(STEAM_DECK_SCREEN) {
        Look::SteamDeck
    } else {
        Look::Enhanced
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Original,
    Modern,
    Custom,
}

pub const ACTIONS: [(usize, &str); 7] = [
    (0, "Accelerate"),
    (4, "Brake / Delete"),
    (5, "Gear up"),
    (3, "Gear down"),
    (2, "Change camera"),
    (1, "Back / Pause"),
    (7, "Start / Confirm"),
];

pub const PAD_BUTTONS: [(u8, &str); 10] = [
    (1, "A"),
    (2, "B"),
    (3, "X"),
    (4, "Y"),
    (5, "LB"),
    (6, "RB"),
    (7, "Back"),
    (8, "Start"),
    (9, "LT"),
    (10, "RT"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Original,
    Enhanced,
    SteamDeck,
    Custom,
}

impl Look {
    /// The looks `look =` / `--look` names (Custom is any other mix).
    pub const NAMED: [Look; 3] = [Look::Original, Look::Enhanced, Look::SteamDeck];

    /// The `launcher.cfg` value (`config::LOOKS`); `None` for Custom.
    pub fn key(self) -> Option<&'static str> {
        match self {
            Look::Original => Some("original"),
            Look::Enhanced => Some("enhanced"),
            Look::SteamDeck => Some("steam_deck"),
            Look::Custom => None,
        }
    }

    pub fn from_key(key: &str) -> Option<Look> {
        Look::NAMED.into_iter().find(|look| look.key() == Some(key))
    }

    /// The look's picture values; `None` for Custom.
    pub fn picture(self) -> Option<Picture> {
        match self {
            Look::Original => Some(Picture::ORIGINAL),
            Look::Enhanced => Some(Picture::enhanced(None)),
            Look::SteamDeck => Some(Picture::STEAM_DECK),
            Look::Custom => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    pub which: Game,
    pub game: String,
    pub saves: String,
    pub picture: Picture,
    pub look: Look,
    pub rumble: u32,
    pub deadzone: u32,
    pub gamepad_axes: bool,
    pub scaler: Scaler,
    pub buttons: [u8; 8],
    pub layout: Layout,
}

pub const FILTERS: [(TextureFilter, &str); 4] = [
    (TextureFilter::Original, "CRT Monitor"),
    (TextureFilter::Fsr, "FSR (Super Res)"),
    (TextureFilter::Sharp, "Sharp (Pixel)"),
    (TextureFilter::Smooth, "Smooth (Bilinear)"),
];

pub const RUMBLES: [(u32, &str); 4] = [(0, "Off"), (30, "Light"), (60, "Medium"), (100, "Strong")];

pub const DEADZONES: [(u32, &str); 4] = [
    (0, "0% (Direct)"),
    (5, "5%"),
    (8, "8% (Original)"),
    (15, "15%"),
];

pub const SCALERS: [(Scaler, &str, &str); 4] = [
    (
        Scaler::Nearest,
        "Sharp",
        "Every game pixel becomes a crisp block. Best for the 1995-1997 artwork.",
    ),
    (
        Scaler::Pixel,
        "Even pixels",
        "Crisp blocks, with only their edges blended so all are the same size.",
    ),
    (
        Scaler::Fsr,
        "FSR",
        "AMD FSR: smooth, then sharpened. Softer than Sharp.",
    ),
    (
        Scaler::Linear,
        "Smooth",
        "Plain smoothing. The softest look.",
    ),
];

pub const WINDOW: (f32, f32) = (980.0, 700.0);

/// A size in egui points as physical pixels, given the display's native
/// pixels per point (1.0 when unknown or invalid).
pub fn physical_size(points: (f32, f32), native: f32) -> (u32, u32) {
    let scale = if native.is_finite() && native > 0.0 {
        native
    } else {
        1.0
    };
    (
        (points.0 * scale).round() as u32,
        (points.1 * scale).round() as u32,
    )
}

/// The race sizes offered in the Picture tab. A size saved in
/// `launcher.cfg` that is not one of them (e.g. 3440x1440) gets its own chip,
/// so it shows as selected and is kept when saving.
pub fn resolutions(
    screen: Option<(u32, u32)>,
    current: Option<(u32, u32)>,
) -> Vec<(Option<(u32, u32)>, String)> {
    let mut out = vec![
        (None, "4:3 (1280×960)".to_string()),
        (Some((1280, 720)), "720p".to_string()),
        (Some((1600, 900)), "900p".to_string()),
        (Some((1920, 1080)), "1080p".to_string()),
        (Some((2560, 1440)), "1440p".to_string()),
        (Some((3840, 2160)), "4K".to_string()),
    ];
    if screen.and_then(landscape) == Some(STEAM_DECK_SCREEN) {
        out.insert(2, (Some(STEAM_DECK_SCREEN), "Steam Deck".to_string()));
    }
    if let Some((w, h)) = current
        && (w, h) != config::FULLSCREEN
        && !out.iter().any(|(r, _)| *r == current)
    {
        let area = u64::from(w) * u64::from(h);
        let at = out[1..]
            .iter()
            .position(|(r, _)| r.is_some_and(|(rw, rh)| u64::from(rw) * u64::from(rh) > area))
            .map_or(out.len(), |i| i + 1);
        out.insert(at, (current, format!("{w}×{h}")));
    }
    out
}

impl Form {
    pub fn new(s: &Settings, screen: Option<(u32, u32)>) -> Form {
        // `look =` sets the picture values the file doesn't set after it.
        let s = &s.clone().with_look();
        let path = |p: &Option<PathBuf>| {
            p.as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default()
        };
        let which = s.which_game();
        let mut renderer = s.renderer_choice();
        if !renderer.is_supported_for(which, true) {
            renderer = RendererChoice::Auto;
        }
        let resolution = if s.resolution == Some(config::FULLSCREEN) {
            Some((1920, 1080))
        } else if s.resolution.is_none() && screen.and_then(landscape) == Some(STEAM_DECK_SCREEN) {
            Some(STEAM_DECK_SCREEN)
        } else {
            s.race_resolution()
        };
        let picture = Picture {
            renderer,
            resolution,
            fullscreen: s.fullscreen_enabled(),
            widescreen: s.widescreen_enabled(),
            extended_draw_distance: s.extended_draw_distance_enabled(),
            texture_filter: s.effective_filter(),
            frame_generation: s.frame_generation_enabled(),
            vsync: s.vsync_enabled(),
        };
        let buttons = s.buttons.unwrap_or(config::DEFAULT_BUTTONS);
        Form {
            which,
            game: path(&s.game),
            saves: path(&s.saves),
            picture,
            look: Form::look_of(&picture, screen),
            rumble: s.rumble_strength(),
            deadzone: s.deadzone.unwrap_or(0),
            gamepad_axes: s.gamepad_axes != Some(false),
            scaler: s.scaler.unwrap_or(Scaler::Fsr),
            buttons,
            layout: Form::layout_of(&buttons),
        }
    }

    pub fn set_which(&mut self, which: Game, has_dos_glide: bool, screen: Option<(u32, u32)>) {
        self.which = which;
        if !self.picture.renderer.is_supported_for(which, has_dos_glide) {
            self.picture.renderer = RendererChoice::Auto;
            self.look = Form::look_of(&self.picture, screen);
        }
    }

    pub fn layout_of(buttons: &[u8; 8]) -> Layout {
        match *buttons {
            config::ORIGINAL_BUTTONS => Layout::Original,
            config::MODERN_BUTTONS | config::LEGACY_MODERN_BUTTONS => Layout::Modern,
            _ => Layout::Custom,
        }
    }

    pub fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
        match layout {
            Layout::Original => self.buttons = config::ORIGINAL_BUTTONS,
            Layout::Modern => self.buttons = config::MODERN_BUTTONS,
            Layout::Custom => {}
        }
    }

    pub fn pad_button(&self, k: usize) -> u8 {
        match self.buttons[k] {
            0 => k as u8 + 1,
            b => b,
        }
    }

    pub fn set_pad_button(&mut self, k: usize, button: u8) {
        if self.pad_button(k) != button {
            for i in 0..8 {
                self.buttons[i] = self.pad_button(i);
            }
            self.buttons[k] = button;
            self.layout = Form::layout_of(&self.buttons);
        }
    }

    pub fn look_of(picture: &Picture, screen: Option<(u32, u32)>) -> Look {
        if *picture == Picture::ORIGINAL {
            Look::Original
        } else if *picture == Picture::enhanced(screen) {
            Look::Enhanced
        } else if *picture == Picture::STEAM_DECK {
            Look::SteamDeck
        } else {
            Look::Custom
        }
    }

    pub fn set_look(&mut self, look: Look, screen: Option<(u32, u32)>) {
        self.look = look;
        match look {
            Look::Original => self.picture = Picture::ORIGINAL,
            Look::Enhanced => self.picture = Picture::enhanced(screen),
            Look::SteamDeck => self.picture = Picture::STEAM_DECK,
            Look::Custom => {}
        }
    }

    /// The settings the window shows, as `launcher.cfg` values.
    pub fn settings(&self) -> Settings {
        let p = &self.picture;
        let path = |s: &str| Some(PathBuf::from(s.trim())).filter(|p| !p.as_os_str().is_empty());
        Settings {
            which: Some(self.which),
            look: self.look.key().and(Some(self.look)),
            game: path(&self.game),
            saves: path(&self.saves),
            runtime: None,
            dosbox: None,
            renderer: Some(p.renderer),
            resolution: Some(p.resolution.unwrap_or(config::ORIGINAL)),
            fullscreen: Some(p.fullscreen),
            widescreen: Some(p.widescreen),
            extended_draw_distance: Some(p.extended_draw_distance),
            frame_generation: Some(p.frame_generation),
            vsync: Some(p.vsync),
            texture_filter: Some(p.texture_filter),
            gamepad_axes: Some(self.gamepad_axes),
            deadzone: Some(self.deadzone),
            rumble: Some(self.rumble),
            buttons: (self.buttons != config::DEFAULT_BUTTONS).then_some(self.buttons),
            scaler: Some(self.scaler),
        }
    }

    /// `text` with every key the window shows written in place (comments
    /// and other keys kept).
    pub fn save(&self, text: &str) -> String {
        config::save_keys(text, &self.settings(), WINDOW_KEYS)
    }
}

/// The keys the settings window has a control for (all but the
/// launcher-only rows).
pub const WINDOW_KEYS: &[&str] = &[
    "which",
    "game",
    "saves",
    "look",
    "renderer",
    "resolution",
    "fullscreen",
    "widescreen",
    "extended_draw_distance",
    "frame_generation",
    "vsync",
    "texture_filter",
    "gamepad_axes",
    "deadzone",
    "rumble",
    "buttons",
    "scaler",
];

/// The chips for a number option: the curated `table`, plus the saved
/// value when it is not one of them (so it shows and is kept).
pub fn with_saved(table: &[(u32, &'static str)], saved: u32) -> Vec<(u32, String)> {
    let mut out: Vec<(u32, String)> = table.iter().map(|(v, l)| (*v, l.to_string())).collect();
    if !table.iter().any(|(v, _)| *v == saved) {
        let at = out
            .iter()
            .position(|(v, _)| *v > saved)
            .unwrap_or(out.len());
        out.insert(at, (saved, format!("{saved}%")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Option<(u32, u32)> = Some((2560, 1440));

    fn form(text: &str) -> Form {
        Form::new(&Settings::parse_file(text).0, SCREEN)
    }

    #[test]
    fn default_template_starts_as_smart_enhanced_look() {
        let f = form(&config::template());
        assert_eq!(f.which, Game::Screamer);
        assert_eq!(f.look, Look::Enhanced);
        assert_eq!(f.picture, Picture::enhanced(SCREEN));
        assert!(f.gamepad_axes);
        assert_eq!(f.rumble, 60);

        // Steam Deck screen auto-selects Look::SteamDeck when resolution is unset
        let deck_f = Form::new(&Settings::default(), Some(STEAM_DECK_SCREEN));
        assert_eq!(deck_f.look, Look::SteamDeck);
        assert_eq!(deck_f.picture, Picture::STEAM_DECK);
    }

    #[test]
    fn enhanced_and_original_looks_roundtrip_through_save() {
        let mut f = form(&config::template());
        f.set_which(Game::ScreamerRally, true, SCREEN);
        f.set_look(Look::Original, SCREEN);
        let saved_orig = f.save(&config::template());
        let f_orig = form(&saved_orig);
        assert_eq!(f_orig.look, Look::Original);
        assert_eq!(f_orig.picture, Picture::ORIGINAL);
        assert!(!f_orig.picture.extended_draw_distance);

        f.set_look(Look::Enhanced, SCREEN);
        let saved = f.save(&saved_orig);
        let f2 = form(&saved);
        assert_eq!(f2.which, Game::ScreamerRally);
        assert_eq!(f2.look, Look::Enhanced);
        assert_eq!(f2.picture.resolution, Some((1920, 1080)));
        assert!(f2.picture.widescreen);
        assert!(f2.picture.extended_draw_distance);
        assert_eq!(f2.picture.texture_filter, TextureFilter::Sharp);
        assert!(!f2.picture.frame_generation);
    }

    #[test]
    fn switching_game_resets_unsupported_renderer() {
        let mut f = form(&config::template());
        f.set_which(Game::ScreamerRally, true, SCREEN);
        f.picture.renderer = RendererChoice::Voodoo;
        assert_eq!(f.picture.renderer, RendererChoice::Voodoo);

        // Switching to Screamer (1995), which does not have 3dfx Voodoo, resets renderer to Auto
        f.set_which(Game::Screamer, true, SCREEN);
        assert_eq!(f.picture.renderer, RendererChoice::Auto);
    }

    #[test]
    fn the_template_starts_with_the_modern_pad_layout() {
        let f = form(&config::template());
        assert_eq!(f.layout, Layout::Modern);
        assert_eq!(f.buttons[0], 10); // Accelerate = RT
        assert_eq!(f.buttons[4], 9); // Brake = LT
    }

    #[test]
    fn a_saved_custom_size_gets_its_own_chip() {
        let plain = resolutions(None, Some((1920, 1080)));
        assert_eq!(plain.len(), 6);
        assert_eq!(plain[4], (Some((2560, 1440)), "1440p".to_string()));
        assert_eq!(plain[5], (Some((3840, 2160)), "4K".to_string()));
        let custom = resolutions(None, Some((3440, 1440)));
        assert_eq!(custom.len(), 7);
        assert_eq!(custom[5], (Some((3440, 1440)), "3440×1440".to_string()));
        assert_eq!(custom[6], (Some((3840, 2160)), "4K".to_string()));
        assert_eq!(resolutions(None, None).len(), 6);

        // Legacy `resolution = fullscreen` maps to Fullscreen On with 1080p selected.
        let legacy = form("resolution = fullscreen\n");
        assert!(legacy.picture.fullscreen);
        assert_eq!(legacy.picture.resolution, Some((1920, 1080)));
    }

    #[test]
    fn monitor_points_become_pixels() {
        // A Steam Deck at 1.25x scaling reports 1024x640 points.
        assert_eq!(physical_size((1024.0, 640.0), 1.25), STEAM_DECK_SCREEN);
        assert_eq!(physical_size((1920.0, 1080.0), 2.0), (3840, 2160));
        assert_eq!(physical_size((1920.0, 1080.0), 0.0), (1920, 1080));
        assert_eq!(physical_size((1366.4, 768.0), 1.0), (1366, 768));
    }
}
