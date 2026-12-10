//! Checks the routines that make a drawing port against the original routines
//! (`oracle/groups/drawing_ports.c`).
//!
//! Each port is made in memory every byte of which held the same byte before, and its bytes
//! afterwards are compared. The pointer to the port's class routines is left out: the port
//! calls each class's routines by name, and the C port sets that pointer to a tag of its own.

use colonization_rules::port_making::{grport_ctor, grport_init_struct};
use colonization_rules::screen_area::Rect;
use original_check::assert_matches_original;
use original_check::drawing_ports::{area_bytes, filled_port, port_bytes};

/// Nought, all ones and between.
const BYTES_BEFORE: [u8; 3] = [0, 0x5a, 0xff];

/// No area, and areas whose edges are each at the ends of what 16 bits hold and between,
/// so that the width and height wrap both ways.
#[test]
fn grport_init_struct_matches_the_original() {
    const EDGES: [i16; 6] = [i16::MIN, -1, 0, 1, 0x1e0, i16::MAX];
    let mut areas = vec![None];
    for left in EDGES {
        for top in EDGES {
            for right in EDGES {
                for bottom in EDGES {
                    areas.push(Some(Rect {
                        left,
                        top,
                        right,
                        bottom,
                    }));
                }
            }
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for byte in BYTES_BEFORE {
        for area in &areas {
            oracle_input.push(byte);
            oracle_input.push(u8::from(area.is_some()));
            oracle_input.extend(area_bytes(&area.unwrap_or_default()));
            let mut port = filled_port(byte);
            grport_init_struct(&mut port, area.as_ref());
            let class_routines = [byte; 2];
            ported_results.extend(class_routines);
            ported_results.extend(port_bytes(&port));
        }
    }
    assert_matches_original("GRPort_InitStruct", &oracle_input, &ported_results);
}

#[test]
fn grport_ctor_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for byte in BYTES_BEFORE {
        oracle_input.push(byte);
        let mut port = filled_port(byte);
        grport_ctor(&mut port);
        ported_results.extend(port_bytes(&port));
    }
    assert_matches_original("GRPort_ctor", &oracle_input, &ported_results);
}
