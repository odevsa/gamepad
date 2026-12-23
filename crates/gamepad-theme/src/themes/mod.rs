//! Built-in palettes. One file per theme; every token is mandatory.

mod catppuccin;
mod catppuccin_latte;
mod dark;
mod dracula;
mod everforest;
mod gruvbox;
mod light;
mod monokai;
mod nord;
mod one_dark;
mod rose_pine;
mod solarized_dark;
mod solarized_light;
mod tokyo_night;

use crate::{Palette, ThemeId};

pub(crate) fn palette(id: ThemeId) -> Palette {
    match id {
        ThemeId::Light => light::PALETTE,
        ThemeId::Dark => dark::PALETTE,
        ThemeId::Dracula => dracula::PALETTE,
        ThemeId::Catppuccin => catppuccin::PALETTE,
        ThemeId::TokyoNight => tokyo_night::PALETTE,
        ThemeId::OneDark => one_dark::PALETTE,
        ThemeId::Nord => nord::PALETTE,
        ThemeId::Gruvbox => gruvbox::PALETTE,
        ThemeId::Monokai => monokai::PALETTE,
        ThemeId::RosePine => rose_pine::PALETTE,
        ThemeId::Everforest => everforest::PALETTE,
        ThemeId::SolarizedDark => solarized_dark::PALETTE,
        ThemeId::CatppuccinLatte => catppuccin_latte::PALETTE,
        ThemeId::SolarizedLight => solarized_light::PALETTE,
    }
}
