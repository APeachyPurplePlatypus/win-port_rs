//! A native settlement's picture on the map: its tribe's dwelling, the alarm it feels at the
//! power that most threatens it, and its mission's cross.

use crate::arithmetic::{max_int_1040_445d, min_int_1040_4483};
use crate::colony_icon::left_shift;
use crate::control_chain::Controls;
use crate::drawing::{font_height_1040_44cf, Port, Sprite};
use crate::drawn_icons::icon;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_i16, write_table_i16};
use crate::screen_area::{rect_width_1040_44e8, Rect};
use crate::settlement::{self, Settlement};
use crate::tribe::pissed;
use crate::village_threat::village_anger;
use crate::window_classes::ReportWindowParts;
use crate::window_system::msget_text_length_1040_44a9;

const ROUTINE: &str = "TeepeeDraw";

/// The picture is put together on a square of this size, filled with this colour.
const PICTURE_SIZE: i16 = 0x20;
const PICTURE_BACKGROUND: u8 = 0x31;
/// The dwellings of each level of tribe, and the mark of a capital drawn over them.
const FIRST_DWELLING_PICTURE: i16 = 11;
const HIGHEST_LEVEL_PICTURED: i16 = 3;
const CAPITAL_PICTURE: i16 = FIRST_DWELLING_PICTURE + 7;
/// The dwellings of the lowest levels have a colour that becomes the tribe's own.
const HIGHEST_RECOLORED_LEVEL: i16 = 1;
const TRIBE_COLOR_IN_PICTURE: u8 = 0x3c;

/// A zoom from this many eighths on draws the picture without moving it.
const UNMOVED_ZOOM: i16 = 100;
const EIGHTHS: i16 = 8;
const WHOLE_SIZE: (i16, i16) = (1, 1);

/// The colours the alarm is written in, by the entry its mood picks.
const LABEL_COLORS: [u8; 12] = [
    0xfa, 0x7c, 0x24, 0x51, 0x0c, 0xf9, 0x6c, 0x7c, 0x24, 0x51, 0x68, 0x3e,
];
/// The entry of each mood, from calm to furious, in the viewer's own alarm.
const MOOD_COLOR_ENTRIES: [u8; 4] = [6, 7, 8, 0xb];
const ANGER_PER_MOOD_SHIFT: u32 = 5;
const HIGHEST_MOOD: i16 = 3;
/// A tribe this angry is furious with the power whatever its settlement feels.
const WAR_ANGER: i16 = 0x4b;
const NO_ANGER: i16 = 0;
/// The alarm's box is black where the viewer's own alarm is shown.
const VIEWER_BOX_COLOR: u8 = 0;
/// Another power's alarm is shown with this many marks counted.
const OTHER_POWERS_COUNT: i16 = 1;
const ALARM_MARK: u8 = b'!';
/// One mark is written for each of this much of the count, and one for what is left.
const COUNT_PER_MARK: i16 = 4;
/// What is left of the count to its last mark, at most this, writes it in a paler colour.
const LOW_COUNT: i16 = 2;
const PALER_ENTRY_STEP: u8 = 0xfa;
/// The text the marks are written into holds this many before its ending nought.
const MOST_ALARM_MARKS: usize = 0x4f;
/// Where the alarm and the cross are centred, across and down from the picture's corner.
const ALARM_MIDDLE_ACROSS: i16 = 10;
const LABEL_MIDDLE_DOWN: i16 = 0x10;
const LEFT_ALIGNED: i16 = 0;

const MISSION_POWER_MASK: i16 = 0x0f;
const EXPERT_MISSION: i16 = 0x10;
/// The cross of each power's mission.
const MISSION_COLORS: [u8; 4] = [0x3b, 0x7c, 0x65, 0x4b];
const CROSS_MIDDLE_ACROSS: i16 = 0x14;
const CROSS_WIDTH: i16 = 7;
const CROSS_HEIGHT: i16 = 0xc;
/// The cross's outline, then its core, each as the ends of the lines drawn, from the
/// corner of its box.
const CROSS_OUTLINE: [(i16, i16, i16, i16); 4] =
    [(2, 0, 2, 0xc), (5, 0, 5, 0xc), (0, 4, 8, 4), (0, 7, 8, 7)];
const CROSS_CORE: [(i16, i16, i16, i16); 4] =
    [(3, 0, 3, 0xc), (4, 0, 4, 0xc), (0, 5, 8, 5), (0, 6, 8, 6)];

/// The debug option that once wrote the viewer's alarm under the settlement.
const ANGER_LEVELS_SHOWN: i16 = 0x01;

/// The original's `TeepeeDraw`: draws a native settlement's picture on a drawing port at
/// `zoom` eighths of its size, with a box of alarm marks for the power that most
/// threatens it and its mission's cross. The viewer sees its own alarm by its mood, and
/// any other power's as one mark in that power's colour. Drawing it notes no alarm below
/// nought at the viewer.
#[allow(clippy::too_many_arguments)]
pub fn teepee_draw(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    port: &Port,
    settlement_index: i16,
    x: i16,
    y: i16,
    zoom: i16,
    fonts: PopupFonts,
) {
    host.set_sprite_scale(zoom, EIGHTHS);
    let settlement = *settlement_record(game, settlement_index);
    let tribe = i16::from(settlement.owner()).wrapping_sub(i16::from(EUROPEAN_NATION_COUNT));
    let level = tribe_level(game, tribe);
    let mut picture = Sprite::EMPTY;
    host.init_sprite_sized(&mut picture, PICTURE_SIZE, PICTURE_SIZE, PICTURE_BACKGROUND);
    let across = if zoom < UNMOVED_ZOOM {
        x.wrapping_sub(left_shift(game.map_zoom))
    } else {
        x
    };
    let dwelling = FIRST_DWELLING_PICTURE + min_int_1040_4483(HIGHEST_LEVEL_PICTURED, level);
    host.copy_sprite_onto(icon(game, dwelling, ROUTINE), &mut picture);
    if level <= HIGHEST_RECOLORED_LEVEL {
        let tribe_color = tribe_color(game, tribe);
        host.change_sprite_color(&mut picture, TRIBE_COLOR_IN_PICTURE, tribe_color);
    }
    host.draw_sprite(&picture, port, across, y);
    if settlement.is_capital() {
        host.draw_sprite(icon(game, CAPITAL_PICTURE, ROUTINE), port, across, y);
    }

    let threat = village_anger(game, host, controls, report, settlement_index, fonts);
    if threat.power >= 0 {
        let alarm = alarm_shown(game, settlement_index, tribe, threat.power, threat.strength);
        write_alarm(game, host, port, &alarm, across, y);
    }
    let mission = i16::from(settlement_record(game, settlement_index).mission());
    if mission >= 0 {
        draw_mission_cross(game, host, port, mission, across, y);
    }
    if game.debug_flags & ANGER_LEVELS_SHOWN != 0 {
        // The original writes this alarm into its text and never draws it.
        let viewer = game.header.view_nation();
        let _ = table_i16(
            &game.settlements,
            anger_position(settlement_index, viewer),
            ROUTINE,
        );
    }
    host.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
}

fn settlement_record(game: &Game, settlement: i16) -> &Settlement {
    usize::try_from(settlement)
        .ok()
        .and_then(|settlement| game.settlements.get(settlement))
        .unwrap_or_else(|| panic!("{ROUTINE} draws settlement {settlement}, outside the table"))
}

fn tribe_level(game: &Game, tribe: i16) -> i16 {
    let record = usize::try_from(tribe)
        .ok()
        .and_then(|tribe| game.tribes.get(tribe))
        .unwrap_or_else(|| panic!("{ROUTINE} reads the level of tribe {tribe}, outside the table"));
    i16::from(record.level())
}

fn tribe_color(game: &Game, tribe: i16) -> u8 {
    let colors = &game.data_tables.tribe_colours;
    usize::try_from(tribe)
        .ok()
        .and_then(|tribe| colors.get(tribe))
        .copied()
        .unwrap_or_else(|| panic!("{ROUTINE} reads the colour of tribe {tribe}, outside the table"))
}

fn anger_position(settlement: i16, power: i16) -> i32 {
    field_position::<Settlement>(settlement, settlement::ANGER_OFFSET)
        + i32::from(power) * settlement::ANGER_ENTRY_BYTES
}

/// The alarm's marks, the entry of their colour and the colour of their box.
struct Alarm {
    marks: Vec<u8>,
    color_entry: u8,
    box_color: u8,
}

fn alarm_shown(game: &mut Game, settlement: i16, tribe: i16, power: i16, count: i16) -> Alarm {
    let (color_entry, box_color, count) = if game.header.view_nation() == power {
        let mood = viewer_mood(game, settlement, tribe, power);
        (MOOD_COLOR_ENTRIES[mood as usize], VIEWER_BOX_COLOR, count)
    } else {
        let power_color = game.nation_colours[power as usize];
        (power_color, power_color, OTHER_POWERS_COUNT)
    };
    let mut alarm = Alarm {
        marks: Vec::new(),
        color_entry,
        box_color,
    };
    let mut count_left = count;
    while count_left >= 0 {
        if count_left <= LOW_COUNT {
            alarm.color_entry = alarm.color_entry.wrapping_add(PALER_ENTRY_STEP);
        }
        alarm.marks.push(ALARM_MARK);
        count_left = count_left.wrapping_sub(COUNT_PER_MARK);
    }
    assert!(
        alarm.marks.len() <= MOST_ALARM_MARKS,
        "{ROUTINE} writes {} alarm marks for a count of {count}, past the {MOST_ALARM_MARKS} its text holds",
        alarm.marks.len()
    );
    alarm
}

/// The viewer's mood towards the settlement, from its alarm, which is first raised to
/// nought, or furious where the tribe is.
fn viewer_mood(game: &mut Game, settlement: i16, tribe: i16, power: i16) -> i16 {
    let position = anger_position(settlement, power);
    let anger = max_int_1040_445d(NO_ANGER, table_i16(&game.settlements, position, ROUTINE));
    write_table_i16(&mut game.settlements, position, anger, ROUTINE);
    let mood = min_int_1040_4483(anger >> ANGER_PER_MOOD_SHIFT, HIGHEST_MOOD);
    if pissed(&game.tribes, tribe, power) >= WAR_ANGER {
        return HIGHEST_MOOD;
    }
    mood
}

fn write_alarm(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    alarm: &Alarm,
    x: i16,
    y: i16,
) {
    let font = &game.fonts.heading;
    let width = msget_text_length_1040_44a9(host, font, &alarm.marks).wrapping_add(1);
    let height = font_height_1040_44cf(font);
    let left = x.wrapping_add(ALARM_MIDDLE_ACROSS).wrapping_sub(width >> 1);
    let top = y.wrapping_add(LABEL_MIDDLE_DOWN).wrapping_sub(height >> 1);
    let label_box = Rect {
        left,
        top,
        right: left.wrapping_add(width),
        bottom: top.wrapping_add(height),
    };
    host.fill_area(port, &label_box, i16::from(alarm.box_color));
    let color = LABEL_COLORS
        .get(usize::from(alarm.color_entry))
        .copied()
        .unwrap_or_else(|| {
            panic!(
                "{ROUTINE} writes the alarm in colour entry {}, past its {}",
                alarm.color_entry,
                LABEL_COLORS.len()
            )
        });
    host.set_text_color(color);
    let middle = (rect_width_1040_44e8(&label_box) / 2).wrapping_add(label_box.left);
    let down = y.wrapping_add(LABEL_MIDDLE_DOWN);
    for across in [middle, middle.wrapping_sub(1)] {
        host.draw_text(port, font, &alarm.marks, across, down, LEFT_ALIGNED);
    }
}

fn draw_mission_cross(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    mission: i16,
    x: i16,
    y: i16,
) {
    let power = mission & MISSION_POWER_MASK;
    // BUG(1995) B123: the power is masked before the expert's bit is tested.
    let core_color = if power & EXPERT_MISSION != 0 {
        game.nation_colours[power as usize]
    } else {
        *MISSION_COLORS.get(power as usize).unwrap_or_else(|| {
            panic!("{ROUTINE} draws the mission of power {power}, past the four it colours")
        })
    };
    let left = x
        .wrapping_add(CROSS_MIDDLE_ACROSS)
        .wrapping_sub(CROSS_WIDTH >> 1);
    let top = y
        .wrapping_add(LABEL_MIDDLE_DOWN)
        .wrapping_sub(CROSS_HEIGHT >> 1);
    for (color, lines) in [(game.text_color, CROSS_OUTLINE), (core_color, CROSS_CORE)] {
        drawing.set_text_color(color);
        for (from_across, from_down, to_across, to_down) in lines {
            let ends = Rect {
                left: left.wrapping_add(from_across),
                top: top.wrapping_add(from_down),
                right: left.wrapping_add(to_across),
                bottom: top.wrapping_add(to_down),
            };
            drawing.draw_line(port, &ends);
        }
    }
}
