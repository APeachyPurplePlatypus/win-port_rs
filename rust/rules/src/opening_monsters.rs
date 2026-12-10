//! The creatures of the opening animation: when each starts, and drawing each frame of it.

use crate::drawing::{Port, Sprite};
use crate::host::Drawing;

pub const MONSTER_SLOT_COUNT: usize = 7;
pub const TIMED_MONSTER_FRAMES: usize = 8;
pub const MONSTER1_FRAMES: usize = 0xd;
pub const MONSTER2_FRAMES: usize = 0x10;
pub const MONSTER3_FRAMES: usize = 0xe;
pub const MONSTER4_FRAMES: usize = 0x16;
pub const MONSTER5_FRAMES: usize = 0xb;
pub const MONSTER6_FRAMES: usize = 0xd;

/// When, counted in steps of the opening's scroll, a creature starts, for how long, and
/// which creature it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MonsterEvent {
    pub time: i16,
    pub count: i16,
    pub kind: i16,
}

/// A creature being shown: whether it is, its frame, and how many frames are left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MonsterSlot {
    pub active: i8,
    pub frame: i16,
    pub count: i16,
}

/// The parts of the opening window its creatures are drawn from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// The port the scene is drawn on.
    pub scene: Port,
    /// The events as the game's resource lists them, the last with a time of
    /// [`END_OF_EVENTS`].
    pub monster_events: Vec<MonsterEvent>,
    pub scroll: i16,
    pub monster_slots: [MonsterSlot; MONSTER_SLOT_COUNT],
    pub timed_monster: [Sprite; TIMED_MONSTER_FRAMES],
    pub monster1: [Sprite; MONSTER1_FRAMES],
    pub monster2: [Sprite; MONSTER2_FRAMES],
    pub monster3: [Sprite; MONSTER3_FRAMES],
    pub monster4: [Sprite; MONSTER4_FRAMES],
    pub monster5: [Sprite; MONSTER5_FRAMES],
    pub monster6: [Sprite; MONSTER6_FRAMES],
}

/// The time that ends the list of events.
pub const END_OF_EVENTS: i16 = -1;
const SHOWN: i8 = 1;
const NOT_SHOWN: i8 = 0;
const FIRST_FRAME_SHOWN: i16 = 1;

/// A creature that an event starts: the event's kind, its slot, how many frames each count
/// of the event lasts, and where it is drawn.
struct Monster {
    event_kind: i16,
    slot: usize,
    frames_per_count: i16,
    across: i16,
    down: i16,
}

/// In the order they are drawn. No event starts the fifth slot.
const MONSTERS: [Monster; 6] = [
    Monster {
        event_kind: 1,
        slot: 0,
        frames_per_count: 13,
        across: 0x2b4,
        down: 0xe6,
    },
    Monster {
        event_kind: 3,
        slot: 1,
        frames_per_count: 16,
        across: 0x499,
        down: 0x62,
    },
    Monster {
        event_kind: 4,
        slot: 2,
        frames_per_count: 14,
        across: 0x499,
        down: 0x62,
    },
    Monster {
        event_kind: 5,
        slot: 3,
        frames_per_count: 22,
        across: 0x2a1,
        down: 0x6d,
    },
    Monster {
        event_kind: 7,
        slot: 5,
        frames_per_count: 11,
        across: 0x63d,
        down: 0x61,
    },
    Monster {
        event_kind: 8,
        slot: 6,
        frames_per_count: 13,
        across: 0x4ab,
        down: 0x118,
    },
];

/// From each of these steps of the scroll on, the timed creature shows its frame; before
/// the first it shows frame 1.
const TIMED_MONSTER_STEPS: [(i16, usize); 7] = [
    (0x10e, 2),
    (0x132, 3),
    (0x15a, 4),
    (0x186, 5),
    (0x1b8, 6),
    (0x1d8, 7),
    (0x1f8, 6),
];
const TIMED_MONSTER_FIRST_FRAME: usize = 1;
const TIMED_MONSTER_ACROSS: i16 = 0x561;
const TIMED_MONSTER_DOWN: i16 = 0x123;

impl Opening {
    fn frames_of_slot(&self, slot: usize) -> &[Sprite] {
        match slot {
            0 => &self.monster1,
            1 => &self.monster2,
            2 => &self.monster3,
            3 => &self.monster4,
            5 => &self.monster5,
            6 => &self.monster6,
            _ => unreachable!("no creature is drawn in slot {slot}"),
        }
    }
}

fn event_at(opening: &Opening, index: usize) -> MonsterEvent {
    *opening.monster_events.get(index).unwrap_or_else(|| {
        panic!(
            "Opening_DoMonsters reads event {index} of a list of {}",
            opening.monster_events.len()
        )
    })
}

fn frame_in<'a>(frames: &'a [Sprite], frame: i16, routine: &str) -> &'a Sprite {
    usize::try_from(frame)
        .ok()
        .and_then(|frame| frames.get(frame))
        .unwrap_or_else(|| panic!("{routine} draws frame {frame} of {}", frames.len()))
}

/// Starts the creature the event names, if its time is now and it is not shown already.
fn start_monster_of(opening: &mut Opening, event: MonsterEvent) {
    let Some(monster) = MONSTERS
        .iter()
        .find(|monster| monster.event_kind == event.kind)
    else {
        return;
    };
    let slot = &mut opening.monster_slots[monster.slot];
    if event.time != opening.scroll || slot.active != NOT_SHOWN {
        return;
    }
    slot.active = SHOWN;
    slot.frame = FIRST_FRAME_SHOWN;
    slot.count = event.count.wrapping_mul(monster.frames_per_count);
}

/// The original's `Opening_DoMonsters`: starts the creatures whose time has come, draws the
/// timed creature's frame for this point of the scroll, then draws each creature shown at
/// its frame, moving it on a frame and counting one off. The first event is looked at even
/// when it ends the list.
pub fn opening_do_monsters(opening: &mut Opening, host: &mut impl Drawing) {
    const ROUTINE: &str = "Opening_DoMonsters";

    let mut index = 0;
    loop {
        start_monster_of(opening, event_at(opening, index));
        index += 1;
        if event_at(opening, index).time == END_OF_EVENTS {
            break;
        }
    }
    let timed_frame = TIMED_MONSTER_STEPS
        .iter()
        .rev()
        .find(|(from_step, _)| opening.scroll >= *from_step)
        .map_or(TIMED_MONSTER_FIRST_FRAME, |(_, frame)| *frame);
    host.draw_sprite(
        &opening.timed_monster[timed_frame],
        &opening.scene,
        TIMED_MONSTER_ACROSS,
        TIMED_MONSTER_DOWN,
    );
    for monster in &MONSTERS {
        let slot = opening.monster_slots[monster.slot];
        if slot.active != SHOWN {
            continue;
        }
        let frames = opening.frames_of_slot(monster.slot);
        let picture = frame_in(frames, slot.frame, ROUTINE);
        host.draw_sprite(picture, &opening.scene, monster.across, monster.down);
        let frame_count = frames.len() as i16;
        let slot = &mut opening.monster_slots[monster.slot];
        slot.frame = slot.frame.wrapping_add(1);
        if slot.frame >= frame_count {
            slot.frame = 0;
        }
        slot.count = slot.count.wrapping_sub(1);
    }
}

/// The original's `Opening_UnDoMonsters`: draws the first frame of each creature shown, and
/// stops showing those whose frames have run out.
pub fn opening_un_do_monsters(opening: &mut Opening, host: &mut impl Drawing) {
    for monster in &MONSTERS {
        let slot = opening.monster_slots[monster.slot];
        if slot.active != SHOWN {
            continue;
        }
        let first_frame = &opening.frames_of_slot(monster.slot)[0];
        host.draw_sprite(first_frame, &opening.scene, monster.across, monster.down);
        if slot.count == 0 {
            opening.monster_slots[monster.slot].active = NOT_SHOWN;
        }
    }
}
