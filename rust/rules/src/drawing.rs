//! The sizes of what the game draws with and on: fonts, drawing ports and pictures.

use crate::far_pointer::FarPointer;
use crate::screen_area::{Point, Rect};
use crate::window_ref::WindowRef;

/// A font the game writes with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Font {
    /// The font's handle in the system.
    pub handle: i16,
    pub height: i16,
}

impl Font {
    pub const UNLOADED: Font = Font {
        handle: 0,
        height: 0,
    };
}

/// The fonts the game keeps loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fonts {
    pub small: Font,
    pub heading: Font,
    pub report: Font,
    pub report_small: Font,
    /// The fonts of the lines that describe a square: for a small desktop and a large one.
    pub info_small: Font,
    pub info_large: Font,
    pub tiny: Font,
    /// The font of a child window's title bar.
    pub title: Font,
    pub number: Font,
}

impl Fonts {
    /// The fonts as they are before the game loads them.
    pub const UNLOADED: Fonts = Fonts {
        small: Font::UNLOADED,
        heading: Font::UNLOADED,
        report: Font::UNLOADED,
        report_small: Font::UNLOADED,
        info_small: Font::UNLOADED,
        info_large: Font::UNLOADED,
        tiny: Font::UNLOADED,
        title: Font::UNLOADED,
        number: Font::UNLOADED,
    };
}

/// A surface the game draws on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Port {
    pub width: i16,
    pub height: i16,
    /// How many bytes one row of the surface takes.
    pub row_bytes: i16,
    /// The area drawing is kept inside.
    pub clip: Rect,
    /// All of the surface, as an area.
    pub bounds: Rect,
    /// Where the surface's pixels are while it is locked, nought while it is not.
    pub pixels: FarPointer,
    /// Where the table of the surface's rows is.
    pub rows: FarPointer,
    /// The number of the colour table the surface's colours were last matched to.
    pub color_seed: i16,
    /// The surface the port draws on, as the system knows it.
    pub window: WindowRef,
}

/// A picture: the bounds it was cut from, the area of it that is drawn, and where its pixels
/// are kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sprite {
    pub bounds: Rect,
    pub area: Rect,
    /// The point of the picture that lands on the place it is drawn at.
    pub hot_spot: Point,
    /// A size the picture keeps, set and read back but never drawn at.
    pub scale_x: i16,
    pub scale_y: i16,
    /// The colour of the picture's pixels that are not drawn.
    pub key: u8,
    /// The handle of the memory the picture's pixels are kept in.
    pub handle: i16,
    /// Where the picture's rows of pixels are while its memory is held.
    pub pixels: FarPointer,
}

impl Sprite {
    /// A picture as the original's are before they are loaded.
    pub const EMPTY: Sprite = Sprite {
        bounds: Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        area: Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        hot_spot: Point { x: 0, y: 0 },
        scale_x: 1,
        scale_y: 1,
        key: 0,
        handle: 0,
        pixels: FarPointer::NONE,
    };

    fn width(&self) -> i16 {
        self.area.right.wrapping_sub(self.area.left)
    }

    fn height(&self) -> i16 {
        self.area.bottom.wrapping_sub(self.area.top)
    }
}

/// The original's `font_height_1010_e73d`: how tall a font's lines are.
pub fn font_height_1010_e73d(font: &Font) -> i16 {
    font.height
}

/// The original's `font_height_1038_8739`: how tall a font's lines are.
pub fn font_height_1038_8739(font: &Font) -> i16 {
    font.height
}

/// The original's `font_height_1040_44cf`: how tall a font's lines are.
pub fn font_height_1040_44cf(font: &Font) -> i16 {
    font.height
}

/// The original's `font_height_1040_a8c4`: how tall a font's lines are.
pub fn font_height_1040_a8c4(font: &Font) -> i16 {
    font.height
}

/// The original's `font_height_1050_9106`: how tall a font's lines are.
pub fn font_height_1050_9106(font: &Font) -> i16 {
    font.height
}

/// The original's `font_height_1058_be4f`: how tall a font's lines are.
pub fn font_height_1058_be4f(font: &Font) -> i16 {
    font.height
}

/// The original's `font_height_1060_695e`: how tall a font's lines are.
pub fn font_height_1060_695e(font: &Font) -> i16 {
    font.height
}

/// The original's `port_width_1008_d707`: how wide a drawing port is.
pub fn port_width_1008_d707(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1008_daf2`: how wide a drawing port is.
pub fn port_width_1008_daf2(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1010_2a67`: how wide a drawing port is.
pub fn port_width_1010_2a67(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1010_2ba0`: how wide a drawing port is.
pub fn port_width_1010_2ba0(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1010_e3a8`: how wide a drawing port is.
pub fn port_width_1010_e3a8(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1010_ebd4`: how wide a drawing port is.
pub fn port_width_1010_ebd4(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1030_e93a`: how wide a drawing port is.
pub fn port_width_1030_e93a(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1030_eee8`: how wide a drawing port is.
pub fn port_width_1030_eee8(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1040_abae`: how wide a drawing port is.
pub fn port_width_1040_abae(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1048_d4f6`: how wide a drawing port is.
pub fn port_width_1048_d4f6(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1048_d853`: how wide a drawing port is.
pub fn port_width_1048_d853(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1050_8b8a`: how wide a drawing port is.
pub fn port_width_1050_8b8a(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1050_922e`: how wide a drawing port is.
pub fn port_width_1050_922e(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1058_bcfb`: how wide a drawing port is.
pub fn port_width_1058_bcfb(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1058_be8e`: how wide a drawing port is.
pub fn port_width_1058_be8e(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1060_65ca`: how wide a drawing port is.
pub fn port_width_1060_65ca(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1060_6886`: how wide a drawing port is.
pub fn port_width_1060_6886(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1060_86c9`: how wide a drawing port is.
pub fn port_width_1060_86c9(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1060_ab1f`: how wide a drawing port is.
pub fn port_width_1060_ab1f(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1060_aef6`: how wide a drawing port is.
pub fn port_width_1060_aef6(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1068_df51`: how wide a drawing port is.
pub fn port_width_1068_df51(port: &Port) -> i16 {
    port.width
}

/// The original's `port_width_1068_e517`: how wide a drawing port is.
pub fn port_width_1068_e517(port: &Port) -> i16 {
    port.width
}

/// The original's `port_height_1008_d720`: how tall a drawing port is.
pub fn port_height_1008_d720(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1008_db11`: how tall a drawing port is.
pub fn port_height_1008_db11(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1010_2a80`: how tall a drawing port is.
pub fn port_height_1010_2a80(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1010_e3c7`: how tall a drawing port is.
pub fn port_height_1010_e3c7(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1010_ebed`: how tall a drawing port is.
pub fn port_height_1010_ebed(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1030_e959`: how tall a drawing port is.
pub fn port_height_1030_e959(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1030_ef01`: how tall a drawing port is.
pub fn port_height_1030_ef01(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1040_abc7`: how tall a drawing port is.
pub fn port_height_1040_abc7(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1048_d7c5`: how tall a drawing port is.
pub fn port_height_1048_d7c5(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1048_d86c`: how tall a drawing port is.
pub fn port_height_1048_d86c(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1050_8ba9`: how tall a drawing port is.
pub fn port_height_1050_8ba9(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1050_9247`: how tall a drawing port is.
pub fn port_height_1050_9247(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1058_bd14`: how tall a drawing port is.
pub fn port_height_1058_bd14(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1058_c045`: how tall a drawing port is.
pub fn port_height_1058_c045(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1060_65e3`: how tall a drawing port is.
pub fn port_height_1060_65e3(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1060_699d`: how tall a drawing port is.
pub fn port_height_1060_699d(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1060_86e2`: how tall a drawing port is.
pub fn port_height_1060_86e2(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1060_ab38`: how tall a drawing port is.
pub fn port_height_1060_ab38(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1060_af15`: how tall a drawing port is.
pub fn port_height_1060_af15(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1068_9886`: how tall a drawing port is.
pub fn port_height_1068_9886(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1068_df70`: how tall a drawing port is.
pub fn port_height_1068_df70(port: &Port) -> i16 {
    port.height
}

/// The original's `port_height_1068_e530`: how tall a drawing port is.
pub fn port_height_1068_e530(port: &Port) -> i16 {
    port.height
}

/// The original's `sprite_width_1010_e60f`: how wide the drawn area of a picture is.
pub fn sprite_width_1010_e60f(sprite: &Sprite) -> i16 {
    sprite.width()
}

/// The original's `sprite_width_1038_86f0`: how wide the drawn area of a picture is.
pub fn sprite_width_1038_86f0(sprite: &Sprite) -> i16 {
    sprite.width()
}

/// The original's `sprite_width_1048_e0ee`: how wide the drawn area of a picture is.
pub fn sprite_width_1048_e0ee(sprite: &Sprite) -> i16 {
    sprite.width()
}

/// The original's `sprite_width_1050_83f9`: how wide the drawn area of a picture is.
pub fn sprite_width_1050_83f9(sprite: &Sprite) -> i16 {
    sprite.width()
}

/// The original's `sprite_width_1058_c203`: how wide the drawn area of a picture is.
pub fn sprite_width_1058_c203(sprite: &Sprite) -> i16 {
    sprite.width()
}

/// The original's `sprite_width_1060_60c4`: how wide the drawn area of a picture is.
pub fn sprite_width_1060_60c4(sprite: &Sprite) -> i16 {
    sprite.width()
}

/// The original's `sprite_width_1060_881f`: how wide the drawn area of a picture is.
pub fn sprite_width_1060_881f(sprite: &Sprite) -> i16 {
    sprite.width()
}

/// The original's `sprite_width_1060_aad9`: how wide the drawn area of a picture is.
pub fn sprite_width_1060_aad9(sprite: &Sprite) -> i16 {
    sprite.width()
}

/// The original's `sprite_height_1010_e681`: how tall the drawn area of a picture is.
pub fn sprite_height_1010_e681(sprite: &Sprite) -> i16 {
    sprite.height()
}

/// The original's `sprite_height_1038_8752`: how tall the drawn area of a picture is.
pub fn sprite_height_1038_8752(sprite: &Sprite) -> i16 {
    sprite.height()
}

/// The original's `sprite_height_1058_c24c`: how tall the drawn area of a picture is.
pub fn sprite_height_1058_c24c(sprite: &Sprite) -> i16 {
    sprite.height()
}

/// The original's `sprite_height_1060_69bc`: how tall the drawn area of a picture is.
pub fn sprite_height_1060_69bc(sprite: &Sprite) -> i16 {
    sprite.height()
}

/// The original's `sprite_height_1060_8842`: how tall the drawn area of a picture is.
pub fn sprite_height_1060_8842(sprite: &Sprite) -> i16 {
    sprite.height()
}

/// The original's `sprite_height_1060_aafc`: how tall the drawn area of a picture is.
pub fn sprite_height_1060_aafc(sprite: &Sprite) -> i16 {
    sprite.height()
}

/// The original's `GRPort_GetWin_1038_e355`: the window a drawing port draws in.
pub fn grport_get_win_1038_e355(port: &Port) -> WindowRef {
    port.window
}

/// The original's `port_row_offsets`: where the table of a drawing port's rows is.
pub fn port_row_offsets(port: &Port) -> FarPointer {
    port.rows
}

/// The original's `port_surface_1068_dd01`: where a drawing port's pixels are.
pub fn port_surface_1068_dd01(port: &Port) -> FarPointer {
    port.pixels
}
