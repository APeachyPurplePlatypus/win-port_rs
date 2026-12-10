//! The bytes of the original's drawing port, as the checks build and read them.

use colonization_rules::drawing::Port;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::screen_area::Rect;
use colonization_rules::window_ref::WindowRef;

/// A port every byte of which is `byte`.
pub fn filled_port(byte: u8) -> Port {
    let word = i16::from_le_bytes([byte; 2]);
    let long = u32::from_le_bytes([byte; 4]);
    let area = Rect {
        left: word,
        top: word,
        right: word,
        bottom: word,
    };
    Port {
        width: word,
        height: word,
        row_bytes: word,
        clip: area,
        bounds: area,
        pixels: FarPointer(long),
        rows: FarPointer(long),
        color_seed: word,
        window: WindowRef(long),
    }
}

/// The area's edges as the original keeps them.
pub fn area_bytes(area: &Rect) -> Vec<u8> {
    [area.left, area.top, area.right, area.bottom]
        .iter()
        .flat_map(|edge| edge.to_le_bytes())
        .collect()
}

/// The port's fields after the pointer to its class's routines, in the order and at the
/// widths of the original's class.
pub fn port_bytes(port: &Port) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(port.width.to_le_bytes());
    bytes.extend(port.height.to_le_bytes());
    bytes.extend(port.row_bytes.to_le_bytes());
    bytes.extend(area_bytes(&port.clip));
    bytes.extend(area_bytes(&port.bounds));
    bytes.extend(port.pixels.0.to_le_bytes());
    bytes.extend(port.rows.0.to_le_bytes());
    bytes.extend(port.color_seed.to_le_bytes());
    bytes.extend(port.window.0.to_le_bytes());
    bytes
}
