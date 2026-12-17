//! Design tokens: Liquid Glass, light and dark.
//!
//! The window is a luminous ambient canvas — soft pools of colour drifting
//! behind frosted glass. Every surface is translucent glass: a tinted sheet
//! with a bright specular edge and a deep, quiet shadow. Text is high-contrast
//! ink, and a single system blue carries the answer figure, focus and the main
//! action. Decisions keep their own hues: green for the copy a group keeps,
//! amber for a copy ticked to go, red for destruction.

use nsh_core::element::{AdaptiveColor, Rgba};

/// An sRGB colour with alpha, from bytes.
const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: a as f32 / 255.0,
    }
}

const fn tone(light: Rgba, dark: Rgba) -> AdaptiveColor {
    AdaptiveColor {
        light: light.to_hsla(),
        dark: dark.to_hsla(),
    }
}

pub(crate) mod colors {
    use super::{AdaptiveColor, Rgba, rgba, tone};

    /// The ambient ground behind the glass: a cool pearl wash in light,
    /// midnight blue-black in dark. The live backdrop shader paints colour
    /// over it.
    pub(crate) const BACKGROUND: AdaptiveColor =
        tone(rgba(0xdf, 0xe9, 0xf8, 255), rgba(0x06, 0x0b, 0x1c, 255));
    /// The ground's linear gradient underneath the shader, so a machine
    /// without the GPU shader still gets a soft colour field.
    pub(crate) const BACKGROUND_A: AdaptiveColor =
        tone(rgba(0xd4, 0xe6, 0xff, 255), rgba(0x08, 0x1a, 0x3d, 255));
    pub(crate) const BACKGROUND_B: AdaptiveColor =
        tone(rgba(0xf2, 0xdf, 0xf6, 255), rgba(0x21, 0x0f, 0x46, 255));
    pub(crate) const BACKGROUND_C: AdaptiveColor =
        tone(rgba(0xd6, 0xf4, 0xee, 255), rgba(0x07, 0x34, 0x47, 255));
    /// The folder pane and settings nav: a floating glass sheet of its own.
    pub(crate) const SIDEBAR: AdaptiveColor =
        tone(rgba(255, 255, 255, 92), rgba(255, 255, 255, 18));
    /// Cards, dialogs, menus and text fields: the primary frosted glass sheet.
    pub(crate) const CARD: AdaptiveColor = tone(rgba(255, 255, 255, 120), rgba(30, 40, 68, 112));
    /// A surface that sits on a card or the ground: member tiles, secondary
    /// fills, a hovered row.
    pub(crate) const PANE: AdaptiveColor = tone(rgba(255, 255, 255, 84), rgba(255, 255, 255, 20));
    /// One step above a pane: its hover, and the active navigation pill.
    pub(crate) const ELEVATED: AdaptiveColor =
        tone(rgba(255, 255, 255, 148), rgba(255, 255, 255, 40));
    /// Tracks: the segmented control's groove, the progress rail, empty
    /// preview boxes.
    pub(crate) const INSET: AdaptiveColor = tone(rgba(15, 30, 66, 24), rgba(0, 0, 0, 72));
    /// Glass sheet outlines: a cool hairline in light (the inset specular
    /// highlight in `rest_shadow` supplies the bright rim) and a pale rim in
    /// dark.
    pub(crate) const BORDER: AdaptiveColor = tone(rgba(30, 45, 80, 46), rgba(255, 255, 255, 48));
    /// Rules inside a card, softened so rows read as one sheet.
    pub(crate) const HAIRLINE: AdaptiveColor = tone(rgba(15, 30, 66, 26), rgba(255, 255, 255, 24));
    /// The outline of a field or select trigger: a firmer edge than a sheet,
    /// so empty inputs and off switches still have a visible boundary.
    pub(crate) const CONTROL_BORDER: AdaptiveColor =
        tone(rgba(30, 45, 80, 96), rgba(255, 255, 255, 72));
    /// Reading ink: deep navy in light, near-white in dark.
    pub(crate) const TEXT: AdaptiveColor =
        tone(rgba(0x0b, 0x12, 0x24, 255), rgba(0xf5, 0xf8, 255, 255));
    /// Secondary copy. The ambient canvas is normalised so this stays above
    /// 4.5:1 on both appearances; glass cards lift it further.
    pub(crate) const MUTED: AdaptiveColor =
        tone(rgba(0x45, 0x50, 0x6a, 255), rgba(0xb3, 0xbe, 0xd6, 255));
    /// Primary action fill: system blue, dark enough for white labels and
    /// bright enough for icons on dark glass.
    pub(crate) const PRIMARY: AdaptiveColor =
        tone(rgba(0x00, 0x66, 0xd6, 255), rgba(0x0a, 0x84, 0xff, 255));
    /// The top and bottom of the primary glass gradient. Both ends carry
    /// white labels at 4.5:1 or better in light and dark; the specular rim
    /// and blue glow keep the button luminous without washing out its copy.
    pub(crate) const PRIMARY_TOP: AdaptiveColor =
        tone(rgba(0x1d, 0x74, 0xdc, 255), rgba(0x22, 0x70, 0xd2, 255));
    pub(crate) const PRIMARY_BOTTOM: AdaptiveColor =
        tone(rgba(0x00, 0x5f, 0xc9, 255), rgba(0x0a, 0x63, 0xcf, 255));
    /// The label on [`PRIMARY`].
    pub(crate) const ON_PRIMARY: AdaptiveColor =
        tone(rgba(255, 255, 255, 255), rgba(255, 255, 255, 255));
    /// The accent: the screen's answer figure, the keyboard focus ring and
    /// luminous selection marks.
    pub(crate) const ACCENT: AdaptiveColor =
        tone(rgba(0x00, 0x66, 0xd6, 255), rgba(0x4d, 0xa9, 0xff, 255));
    /// What is printed on an accent fill.
    pub(crate) const ON_ACCENT: AdaptiveColor =
        tone(rgba(255, 255, 255, 255), rgba(255, 255, 255, 255));
    /// The keeper of a group: a luminous green edge and mark.
    pub(crate) const KEEP: AdaptiveColor =
        tone(rgba(0x18, 0xa5, 0x58, 255), rgba(0x3d, 0xd6, 0x8a, 255));
    /// The pale glass backing of a keeper's badge; words take [`KEEP_INK`].
    pub(crate) const KEEP_WASH: AdaptiveColor = tone(rgba(48, 209, 88, 44), rgba(74, 222, 128, 40));
    pub(crate) const KEEP_INK: AdaptiveColor =
        tone(rgba(0x0b, 0x64, 0x36, 255), rgba(0xa7, 0xf3, 0xc4, 255));
    /// A copy ticked to go: amber on its edge and mark.
    pub(crate) const SELECT: AdaptiveColor =
        tone(rgba(0xff, 0x95, 0x00, 255), rgba(0xff, 0xb3, 0x40, 255));
    pub(crate) const SELECT_WASH: AdaptiveColor =
        tone(rgba(255, 159, 10, 42), rgba(255, 179, 64, 42));
    pub(crate) const SELECT_INK: AdaptiveColor =
        tone(rgba(0x8a, 0x4f, 0x00, 255), rgba(0xff, 0xd6, 0x99, 255));
    /// A glyph drawn on the solid amber tick fill: dark brown reads on both
    /// the light and dark amber.
    pub(crate) const ON_SELECT: AdaptiveColor =
        tone(rgba(0x3a, 0x22, 0x00, 255), rgba(0x3a, 0x22, 0x00, 255));
    /// Error borders and marks. Not text: see [`DANGER_TEXT`].
    pub(crate) const DANGER: AdaptiveColor =
        tone(rgba(0xff, 0x3b, 0x30, 255), rgba(0xff, 0x69, 0x61, 255));
    /// Destructive glass gradient; both ends keep white labels at 4.5:1+.
    pub(crate) const DANGER_TOP: AdaptiveColor =
        tone(rgba(0xd9, 0x30, 0x25, 255), rgba(0xd9, 0x2d, 0x24, 255));
    pub(crate) const DANGER_BOTTOM: AdaptiveColor =
        tone(rgba(0xb9, 0x1c, 0x14, 255), rgba(0xb3, 0x22, 0x1a, 255));
    /// The label on [`DANGER_SURFACE`].
    pub(crate) const ON_DANGER: AdaptiveColor =
        tone(rgba(255, 255, 255, 255), rgba(255, 255, 255, 255));
    /// Error copy on a plain surface.
    pub(crate) const DANGER_TEXT: AdaptiveColor =
        tone(rgba(0xa5, 0x17, 0x17, 255), rgba(0xff, 0x8a, 0x80, 255));
    /// The veil behind a dialog: a dim, bluish glass scrim.
    pub(crate) const SCRIM: AdaptiveColor = tone(rgba(8, 14, 30, 76), rgba(0x00, 0x00, 0x00, 160));
    /// A thinned glass tint for text fields and inset controls.
    pub(crate) const FIELD: AdaptiveColor = tone(rgba(255, 255, 255, 96), rgba(8, 16, 38, 84));
    /// A denser glass tint for floating surfaces: dialogs, menus, popups.
    pub(crate) const FLOATING: AdaptiveColor =
        tone(rgba(255, 255, 255, 156), rgba(24, 32, 56, 164));
    /// The native glass material's tint, laid over what is behind it.
    pub(crate) const GLASS_TINT: AdaptiveColor =
        tone(rgba(255, 255, 255, 20), rgba(92, 150, 255, 16));
    /// A dark capsule laid over arbitrary media (a compare zoom readout), so
    /// its light words keep their contrast whatever the picture behind is.
    pub(crate) const OVERLAY: AdaptiveColor = tone(rgba(8, 14, 30, 204), rgba(8, 14, 30, 212));
    pub(crate) const ON_OVERLAY: AdaptiveColor =
        tone(rgba(255, 255, 255, 255), rgba(255, 255, 255, 255));

    /// Soft dark shadows under glass sheets (fixed alpha: they read well over
    /// both light and dark canvases).
    pub(crate) const SHADOW_REST: Rgba = rgba(10, 20, 48, 34);
    pub(crate) const SHADOW_FLOAT: Rgba = rgba(6, 12, 34, 68);
    pub(crate) const SHADOW_BUTTON: Rgba = rgba(10, 20, 48, 26);
    /// Blue glow under a primary glass action.
    pub(crate) const SHADOW_ACCENT: Rgba = rgba(0, 112, 255, 58);
    /// Red glow under a destructive glass action.
    pub(crate) const SHADOW_DANGER: Rgba = rgba(230, 40, 32, 66);
    /// A subtle white specular highlight along the top inner edge.
    pub(crate) const SPECULAR: Rgba = rgba(255, 255, 255, 128);

    /// A luminous dye for a category of thing — a file's kind, a cleanup
    /// finding's kind — never for a state or an action. A wash behind a tag
    /// and the deep ink its words take.
    #[derive(Debug, Clone, Copy)]
    pub(crate) struct Dye {
        pub(crate) wash: AdaptiveColor,
        pub(crate) ink: AdaptiveColor,
    }

    const fn dye(wash: (Rgba, Rgba), ink: (Rgba, Rgba)) -> Dye {
        Dye {
            wash: tone(wash.0, wash.1),
            ink: tone(ink.0, ink.1),
        }
    }

    /// Blue: documents, and the largest files.
    pub(crate) const AI: Dye = dye(
        (rgba(70, 130, 255, 46), rgba(90, 150, 255, 38)),
        (rgba(0x17, 0x46, 0xa2, 255), rgba(0xb3, 0xd1, 255, 255)),
    );
    /// Violet: video, and files that are damaged or mislabelled.
    pub(crate) const FUJI: Dye = dye(
        (rgba(150, 100, 255, 48), rgba(170, 120, 255, 42)),
        (rgba(0x5b, 0x32, 0xb8, 255), rgba(0xd8, 0xc2, 255, 255)),
    );
    /// Gold: audio. Kept clear of amber's brown so a tag never reads as a
    /// copy ticked to go.
    pub(crate) const YAMABUKI: Dye = dye(
        (rgba(255, 200, 40, 58), rgba(255, 210, 70, 42)),
        (rgba(0x7a, 0x55, 0x00, 255), rgba(0xff, 0xe2, 0x8a, 255)),
    );
    /// Teal: archives, and leftover temp files.
    pub(crate) const ASAGI: Dye = dye(
        (rgba(30, 190, 180, 44), rgba(60, 210, 200, 38)),
        (rgba(0x0c, 0x5f, 0x5a, 255), rgba(0x9e, 0xec, 0xe5, 255)),
    );
    /// Pink: photos, and the metadata photos carry.
    pub(crate) const SAKURA: Dye = dye(
        (rgba(255, 100, 150, 44), rgba(255, 120, 170, 38)),
        (rgba(0x9b, 0x29, 0x4f, 255), rgba(0xff, 0xb8, 0xd0, 255)),
    );
    /// Cool grey: anything else, and what holds nothing at all.
    pub(crate) const NEZUMI: Dye = dye(
        (rgba(120, 130, 150, 46), rgba(150, 165, 190, 36)),
        (rgba(0x3f, 0x47, 0x59, 255), rgba(0xcb, 0xd5, 0xe8, 255)),
    );
}

/// Material tiers: one blur and saturation pair per kind of glass surface,
/// so sheets, floating panes and controls stay in one family.
pub(crate) mod glass {
    /// Sheets on the canvas: cards, side panes, the status capsule.
    pub(crate) const SHEET_BLUR: f32 = 26.0;
    pub(crate) const SHEET_SATURATE: f32 = 1.55;
    /// Surfaces above the page: dialogs, menus, tooltips, toasts, drop sheet.
    pub(crate) const FLOAT_BLUR: f32 = 30.0;
    pub(crate) const FLOAT_SATURATE: f32 = 1.6;
    /// Controls: buttons, fields, select triggers, rail slots.
    pub(crate) const CONTROL_BLUR: f32 = 16.0;
    pub(crate) const CONTROL_SATURATE: f32 = 1.45;
}

/// The type scale: five steps, 12/14/16/28/40. Text is set in points and the
/// engine applies the user's text size to all of it.
pub(crate) mod text {
    /// Meta: paths, counts, hints, badges.
    pub(crate) const CAPTION: f32 = 12.0;
    /// Body, rows, controls.
    pub(crate) const BODY: f32 = 14.0;
    /// Card and section titles, the wordmark.
    pub(crate) const TITLE: f32 = 16.0;
    /// The page title (one per screen).
    pub(crate) const HEADING: f32 = 28.0;
    /// The screen's answer figure, and nothing else.
    pub(crate) const FIGURE: f32 = 40.0;
}

/// The face, bundled in `assets/fonts` (Inter, four weights) and registered
/// at start-up; the ground sets it for everything under it.
pub(crate) mod faces {
    pub(crate) const SANS: &str = "Inter";
}

/// Corner radii: liquid glass floats in soft, generous curves. Sheets take
/// 24, controls 16 (a pill at 32 pt), and anything inset inside them 10, so
/// nested curves stay concentric.
pub(crate) mod radius {
    /// Cards, dialogs, menus, toasts, preview tiles.
    pub(crate) const CARD: f32 = 24.0;
    /// Buttons, fields, rows, badges.
    pub(crate) const CONTROL: f32 = 16.0;
    /// A surface inset inside a card or control: a segment in its groove, a
    /// preview inside its tile.
    pub(crate) const INSET: f32 = 10.0;
}

/// Spacing scale, the relationships the guide names: optical correction,
/// parts of one control, closely related controls, one content group,
/// separate groups, separate sections, region boundaries. `MA` is the empty
/// margin around the work itself: space as a part of the page, not left over.
pub(crate) mod space {
    pub(crate) const XXS: f32 = 2.0;
    pub(crate) const XS: f32 = 4.0;
    pub(crate) const SM: f32 = 8.0;
    pub(crate) const MD: f32 = 12.0;
    pub(crate) const LG: f32 = 16.0;
    pub(crate) const XL: f32 = 24.0;
    pub(crate) const XXL: f32 = 32.0;
    pub(crate) const MA: f32 = 32.0;
}

/// Control frames, in points: every button, field, select and segmented
/// track in a row shares one height, so a toolbar lines up by construction.
pub(crate) mod size {
    /// The desktop default control height.
    pub(crate) const CONTROL: f32 = 32.0;
    /// A dense control inside a row (a member's tick, a row action).
    pub(crate) const COMPACT: f32 = 26.0;
    /// Glyphs: beside a label, in a dense control, in the rail and an empty
    /// preview.
    pub(crate) const ICON: f32 = 16.0;
    pub(crate) const ICON_SMALL: f32 = 14.0;
    pub(crate) const ICON_LARGE: f32 = 20.0;
    /// How far a small target's hit area reaches past its drawn edge.
    pub(crate) const HIT_SLOP: f32 = 4.0;
    /// The keyboard focus ring's width.
    pub(crate) const FOCUS_RING: f32 = 2.0;
}
