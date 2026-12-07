//! Areas of the screen.

/// The original's `InBox`: whether a point is inside an area given by its corner, width and
/// height. The corner's own column and row are outside it. The far edges are worked out in
/// 16 bits.
pub fn in_box(x: i16, y: i16, left: i16, top: i16, width: i16, height: i16) -> bool {
    x > left && y > top && left.wrapping_add(width) > x && top.wrapping_add(height) > y
}
