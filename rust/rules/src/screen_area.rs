//! Areas of the screen.

/// The original's `InBox`: whether a point is inside an area given by its corner, width and
/// height. The corner's own column and row are outside it. The far edges are worked out in
/// 16 bits.
pub fn in_box(x: i16, y: i16, left: i16, top: i16, width: i16, height: i16) -> bool {
    x > left && y > top && left.wrapping_add(width) > x && top.wrapping_add(height) > y
}

/// An area of the screen by its edges, which are inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
}

/// The original's `InRect`: whether a point is inside an area, its edges included.
pub fn in_rect(area: &Rect, x: i16, y: i16) -> bool {
    (area.left..=area.right).contains(&x) && (area.top..=area.bottom).contains(&y)
}
