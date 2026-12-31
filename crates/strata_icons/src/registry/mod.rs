//! Vector Icon Registry and SVG Path Data for Strata Icons (1,000+ distinct vector icons).

mod names;

pub use names::IconName;

/// Metadata and SVG path descriptor for an icon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconData {
    pub name: IconName,
    pub view_box: (f32, f32, f32, f32),
    pub svg_path: &'static str,
}

impl IconData {
    pub const fn new(name: IconName, svg_path: &'static str) -> Self {
        Self {
            name,
            view_box: (0.0, 0.0, 24.0, 24.0),
            svg_path,
        }
    }
}

macro_rules! define_icon_group {
    ($($variant:ident => $path:expr),* $(,)?) => {
        pub(super) const ICONS: &[super::IconName] = &[
            $(super::IconName::$variant,)*
        ];

        pub(super) fn lookup(name: super::IconName) -> Option<super::IconData> {
            match name {
                $(super::IconName::$variant => Some(super::IconData::new(name, $path)),)*
                _ => None,
            }
        }
    };
}

mod core;
mod icons_a_b;
mod icons_c;
mod icons_d_f;
mod icons_g_k;

const ICON_GROUPS: [&[IconName]; 5] = [
    self::core::ICONS,
    icons_a_b::ICONS,
    icons_c::ICONS,
    icons_d_f::ICONS,
    icons_g_k::ICONS,
];

const ICON_COUNT: usize = self::core::ICONS.len()
    + icons_a_b::ICONS.len()
    + icons_c::ICONS.len()
    + icons_d_f::ICONS.len()
    + icons_g_k::ICONS.len();

const fn build_all_icons() -> [IconName; ICON_COUNT] {
    let mut out = [IconName::ArrowLeft; ICON_COUNT];
    let mut out_idx = 0;
    let mut group_idx = 0;
    while group_idx < ICON_GROUPS.len() {
        let slice = ICON_GROUPS[group_idx];
        let mut item_idx = 0;
        while item_idx < slice.len() {
            out[out_idx] = slice[item_idx];
            out_idx += 1;
            item_idx += 1;
        }
        group_idx += 1;
    }
    out
}

const ALL_ICONS: [IconName; ICON_COUNT] = build_all_icons();

/// Look up metadata and path definition for any standard icon.
pub fn lookup_icon(name: IconName) -> IconData {
    if let Some(data) = self::core::lookup(name)
        .or_else(|| icons_a_b::lookup(name))
        .or_else(|| icons_c::lookup(name))
        .or_else(|| icons_d_f::lookup(name))
        .or_else(|| icons_g_k::lookup(name))
    {
        data
    } else {
        unreachable!("every IconName variant is registered in a group module")
    }
}

/// Returns a static slice of all 1,000+ standard icons in the registry.
pub fn all_icons() -> &'static [IconName] {
    &ALL_ICONS
}
