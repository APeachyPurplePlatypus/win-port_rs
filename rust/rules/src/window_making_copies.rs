//! Each code module's own copies of the routines that make and let go of the parts every
//! window object has.
//!
//! The original compiled these into every module that makes or lets go of a window object,
//! each from the same source, so each copy does what the first does.

use crate::event_table::{event_table_ctor_1008_e46f, event_table_dtor_1008_e4b1, EventTable};
use crate::host::{Drawing, WindowSystem};
use crate::window_making::{
    dialog_win_ctor_1008_e502, dialog_win_dtor_1008_e575, event_win_ctor_1008_d500,
    event_win_dtor_1008_d632, game_win_ctor_1008_d8ee, game_win_dtor_1008_d965, GameWindowParts,
};
use crate::window_object::DialogWindow;
use crate::window_ref::{EventWindow, Screen};

/// The original's `EventWin_ctor_1010_28a9`: module 1010's copy of [`event_win_ctor_1008_d500`].
pub fn event_win_ctor_1010_28a9(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
}

/// The original's `EventWin_ctor_1010_efd1`: module 1010's copy of [`event_win_ctor_1008_d500`].
pub fn event_win_ctor_1010_efd1(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
}

/// The original's `EventWin_ctor_1020_af50`: module 1020's copy of [`event_win_ctor_1008_d500`].
pub fn event_win_ctor_1020_af50(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
}

/// The original's `EventWin_ctor_1030_f182`: module 1030's copy of [`event_win_ctor_1008_d500`].
pub fn event_win_ctor_1030_f182(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
}

/// The original's `EventWin_ctor_1038_8a1d`: module 1038's copy of [`event_win_ctor_1008_d500`].
pub fn event_win_ctor_1038_8a1d(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
}

/// The original's `EventWin_ctor_1040_b2a4`: module 1040's copy of [`event_win_ctor_1008_d500`].
pub fn event_win_ctor_1040_b2a4(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
}

/// The original's `EventWin_ctor_1048_ebff`: module 1048's copy of [`event_win_ctor_1008_d500`].
pub fn event_win_ctor_1048_ebff(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
}

/// The original's `EventWin_ctor_1050_956d`: module 1050's copy of [`event_win_ctor_1008_d500`].
pub fn event_win_ctor_1050_956d(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
}

/// The original's `EventWin_ctor_1058_c709`: module 1058's copy of [`event_win_ctor_1008_d500`].
pub fn event_win_ctor_1058_c709(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
}

/// The original's `EventWin_ctor_1060_6a56`: module 1060's copy of [`event_win_ctor_1008_d500`].
pub fn event_win_ctor_1060_6a56(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
}

/// The original's `EventWin_ctor_1060_850b`: module 1060's copy of [`event_win_ctor_1008_d500`].
pub fn event_win_ctor_1060_850b(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
}

/// The original's `EventWin_ctor_1068_e549`: module 1068's copy of [`event_win_ctor_1008_d500`].
pub fn event_win_ctor_1068_e549(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
}

/// The original's `EventWin_dtor_1010_2a99`: module 1010's copy of [`event_win_dtor_1008_d632`].
pub fn event_win_dtor_1010_2a99(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The original's `EventWin_dtor_1010_ef7a`: module 1010's copy of [`event_win_dtor_1008_d632`].
pub fn event_win_dtor_1010_ef7a(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The original's `EventWin_dtor_1020_b088`: module 1020's copy of [`event_win_dtor_1008_d632`].
pub fn event_win_dtor_1020_b088(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The original's `EventWin_dtor_1030_f251`: module 1030's copy of [`event_win_dtor_1008_d632`].
pub fn event_win_dtor_1030_f251(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The original's `EventWin_dtor_1038_8f42`: module 1038's copy of [`event_win_dtor_1008_d632`].
pub fn event_win_dtor_1038_8f42(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The original's `EventWin_dtor_1040_b373`: module 1040's copy of [`event_win_dtor_1008_d632`].
pub fn event_win_dtor_1040_b373(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The original's `EventWin_dtor_1048_eba8`: module 1048's copy of [`event_win_dtor_1008_d632`].
pub fn event_win_dtor_1048_eba8(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The original's `EventWin_dtor_1050_9013`: module 1050's copy of [`event_win_dtor_1008_d632`].
pub fn event_win_dtor_1050_9013(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The original's `EventWin_dtor_1058_c7d8`: module 1058's copy of [`event_win_dtor_1008_d632`].
pub fn event_win_dtor_1058_c7d8(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The original's `EventWin_dtor_1060_6fec`: module 1060's copy of [`event_win_dtor_1008_d632`].
pub fn event_win_dtor_1060_6fec(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The original's `EventWin_dtor_1060_86fb`: module 1060's copy of [`event_win_dtor_1008_d632`].
pub fn event_win_dtor_1060_86fb(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The original's `EventWin_dtor_1068_e618`: module 1068's copy of [`event_win_dtor_1008_d632`].
pub fn event_win_dtor_1068_e618(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The original's `DialogWin_ctor_1010_2ee7`: module 1010's copy of [`dialog_win_ctor_1008_e502`].
pub fn dialog_win_ctor_1010_2ee7(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    dialog_win_ctor_1008_e502(screen, table, events, dialog);
}

/// The original's `DialogWin_ctor_1010_ec79`: module 1010's copy of [`dialog_win_ctor_1008_e502`].
pub fn dialog_win_ctor_1010_ec79(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    dialog_win_ctor_1008_e502(screen, table, events, dialog);
}

/// The original's `DialogWin_ctor_1020_ad8c`: module 1020's copy of [`dialog_win_ctor_1008_e502`].
pub fn dialog_win_ctor_1020_ad8c(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    dialog_win_ctor_1008_e502(screen, table, events, dialog);
}

/// The original's `DialogWin_ctor_1030_efa0`: module 1030's copy of [`dialog_win_ctor_1008_e502`].
pub fn dialog_win_ctor_1030_efa0(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    dialog_win_ctor_1008_e502(screen, table, events, dialog);
}

/// The original's `DialogWin_ctor_1038_8b66`: module 1038's copy of [`dialog_win_ctor_1008_e502`].
pub fn dialog_win_ctor_1038_8b66(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    dialog_win_ctor_1008_e502(screen, table, events, dialog);
}

/// The original's `DialogWin_ctor_1040_af9c`: module 1040's copy of [`dialog_win_ctor_1008_e502`].
pub fn dialog_win_ctor_1040_af9c(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    dialog_win_ctor_1008_e502(screen, table, events, dialog);
}

/// The original's `DialogWin_ctor_1048_e757`: module 1048's copy of [`dialog_win_ctor_1008_e502`].
pub fn dialog_win_ctor_1048_e757(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    dialog_win_ctor_1008_e502(screen, table, events, dialog);
}

/// The original's `DialogWin_ctor_1050_9316`: module 1050's copy of [`dialog_win_ctor_1008_e502`].
pub fn dialog_win_ctor_1050_9316(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    dialog_win_ctor_1008_e502(screen, table, events, dialog);
}

/// The original's `DialogWin_ctor_1058_c57c`: module 1058's copy of [`dialog_win_ctor_1008_e502`].
pub fn dialog_win_ctor_1058_c57c(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    dialog_win_ctor_1008_e502(screen, table, events, dialog);
}

/// The original's `DialogWin_ctor_1060_6c34`: module 1060's copy of [`dialog_win_ctor_1008_e502`].
pub fn dialog_win_ctor_1060_6c34(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    dialog_win_ctor_1008_e502(screen, table, events, dialog);
}

/// The original's `DialogWin_ctor_1060_89b6`: module 1060's copy of [`dialog_win_ctor_1008_e502`].
pub fn dialog_win_ctor_1060_89b6(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    dialog_win_ctor_1008_e502(screen, table, events, dialog);
}

/// The original's `DialogWin_ctor_1068_e299`: module 1068's copy of [`dialog_win_ctor_1008_e502`].
pub fn dialog_win_ctor_1068_e299(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    dialog_win_ctor_1008_e502(screen, table, events, dialog);
}

/// The original's `DialogWin_dtor_1010_2ff3`: module 1010's copy of [`dialog_win_dtor_1008_e575`].
pub fn dialog_win_dtor_1010_2ff3(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    dialog_win_dtor_1008_e575(system, screen, table);
}

/// The original's `DialogWin_dtor_1010_ec36`: module 1010's copy of [`dialog_win_dtor_1008_e575`].
pub fn dialog_win_dtor_1010_ec36(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    dialog_win_dtor_1008_e575(system, screen, table);
}

/// The original's `DialogWin_dtor_1020_adff`: module 1020's copy of [`dialog_win_dtor_1008_e575`].
pub fn dialog_win_dtor_1020_adff(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    dialog_win_dtor_1008_e575(system, screen, table);
}

/// The original's `DialogWin_dtor_1030_f115`: module 1030's copy of [`dialog_win_dtor_1008_e575`].
pub fn dialog_win_dtor_1030_f115(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    dialog_win_dtor_1008_e575(system, screen, table);
}

/// The original's `DialogWin_dtor_1038_902c`: module 1038's copy of [`dialog_win_dtor_1008_e575`].
pub fn dialog_win_dtor_1038_902c(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    dialog_win_dtor_1008_e575(system, screen, table);
}

/// The original's `DialogWin_dtor_1040_b00f`: module 1040's copy of [`dialog_win_dtor_1008_e575`].
pub fn dialog_win_dtor_1040_b00f(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    dialog_win_dtor_1008_e575(system, screen, table);
}

/// The original's `DialogWin_dtor_1048_e714`: module 1048's copy of [`dialog_win_dtor_1008_e575`].
pub fn dialog_win_dtor_1048_e714(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    dialog_win_dtor_1008_e575(system, screen, table);
}

/// The original's `DialogWin_dtor_1050_9260`: module 1050's copy of [`dialog_win_dtor_1008_e575`].
pub fn dialog_win_dtor_1050_9260(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    dialog_win_dtor_1008_e575(system, screen, table);
}

/// The original's `DialogWin_dtor_1058_c5ef`: module 1058's copy of [`dialog_win_dtor_1008_e575`].
pub fn dialog_win_dtor_1058_c5ef(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    dialog_win_dtor_1008_e575(system, screen, table);
}

/// The original's `DialogWin_dtor_1060_70d6`: module 1060's copy of [`dialog_win_dtor_1008_e575`].
pub fn dialog_win_dtor_1060_70d6(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    dialog_win_dtor_1008_e575(system, screen, table);
}

/// The original's `DialogWin_dtor_1060_8a9f`: module 1060's copy of [`dialog_win_dtor_1008_e575`].
pub fn dialog_win_dtor_1060_8a9f(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    dialog_win_dtor_1008_e575(system, screen, table);
}

/// The original's `DialogWin_dtor_1068_e30c`: module 1068's copy of [`dialog_win_dtor_1008_e575`].
pub fn dialog_win_dtor_1068_e30c(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    dialog_win_dtor_1008_e575(system, screen, table);
}

/// The original's `GameWin_ctor_1010_2bd6`: module 1010's copy of [`game_win_ctor_1008_d8ee`].
pub fn game_win_ctor_1010_2bd6(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `GameWin_ctor_1010_e2f8`: module 1010's copy of [`game_win_ctor_1008_d8ee`].
pub fn game_win_ctor_1010_e2f8(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `GameWin_ctor_1020_aa4a`: module 1020's copy of [`game_win_ctor_1008_d8ee`].
pub fn game_win_ctor_1020_aa4a(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `GameWin_ctor_1030_ed63`: module 1030's copy of [`game_win_ctor_1008_d8ee`].
pub fn game_win_ctor_1030_ed63(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `GameWin_ctor_1038_89a6`: module 1038's copy of [`game_win_ctor_1008_d8ee`].
pub fn game_win_ctor_1038_89a6(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `GameWin_ctor_1040_a6a2`: module 1040's copy of [`game_win_ctor_1008_d8ee`].
pub fn game_win_ctor_1040_a6a2(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `GameWin_ctor_1048_dc74`: module 1048's copy of [`game_win_ctor_1008_d8ee`].
pub fn game_win_ctor_1048_dc74(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `GameWin_ctor_1050_84a8`: module 1050's copy of [`game_win_ctor_1008_d8ee`].
pub fn game_win_ctor_1050_84a8(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `GameWin_ctor_1058_bf4a`: module 1058's copy of [`game_win_ctor_1008_d8ee`].
pub fn game_win_ctor_1058_bf4a(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `GameWin_ctor_1060_69df`: module 1060's copy of [`game_win_ctor_1008_d8ee`].
pub fn game_win_ctor_1060_69df(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `GameWin_ctor_1060_8494`: module 1060's copy of [`game_win_ctor_1008_d8ee`].
pub fn game_win_ctor_1060_8494(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `GameWin_ctor_1068_d654`: module 1068's copy of [`game_win_ctor_1008_d8ee`].
pub fn game_win_ctor_1068_d654(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `GameWin_dtor_1010_2daa`: module 1010's copy of [`game_win_dtor_1008_d965`].
pub fn game_win_dtor_1010_2daa(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    game_win_dtor_1008_d965(host, window);
}

/// The original's `GameWin_dtor_1010_e273`: module 1010's copy of [`game_win_dtor_1008_d965`].
pub fn game_win_dtor_1010_e273(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    game_win_dtor_1008_d965(host, window);
}

/// The original's `GameWin_dtor_1020_aac1`: module 1020's copy of [`game_win_dtor_1008_d965`].
pub fn game_win_dtor_1020_aac1(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    game_win_dtor_1008_d965(host, window);
}

/// The original's `GameWin_dtor_1030_ee89`: module 1030's copy of [`game_win_dtor_1008_d965`].
pub fn game_win_dtor_1030_ee89(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    game_win_dtor_1008_d965(host, window);
}

/// The original's `GameWin_dtor_1038_8f99`: module 1038's copy of [`game_win_dtor_1008_d965`].
pub fn game_win_dtor_1038_8f99(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    game_win_dtor_1008_d965(host, window);
}

/// The original's `GameWin_dtor_1040_a719`: module 1040's copy of [`game_win_dtor_1008_d965`].
pub fn game_win_dtor_1040_a719(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    game_win_dtor_1008_d965(host, window);
}

/// The original's `GameWin_dtor_1048_dbef`: module 1048's copy of [`game_win_dtor_1008_d965`].
pub fn game_win_dtor_1048_dbef(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    game_win_dtor_1008_d965(host, window);
}

/// The original's `GameWin_dtor_1050_8044`: module 1050's copy of [`game_win_dtor_1008_d965`].
pub fn game_win_dtor_1050_8044(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    game_win_dtor_1008_d965(host, window);
}

/// The original's `GameWin_dtor_1058_bfc1`: module 1058's copy of [`game_win_dtor_1008_d965`].
pub fn game_win_dtor_1058_bfc1(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    game_win_dtor_1008_d965(host, window);
}

/// The original's `GameWin_dtor_1060_7043`: module 1060's copy of [`game_win_dtor_1008_d965`].
pub fn game_win_dtor_1060_7043(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    game_win_dtor_1008_d965(host, window);
}

/// The original's `GameWin_dtor_1060_8752`: module 1060's copy of [`game_win_dtor_1008_d965`].
pub fn game_win_dtor_1060_8752(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    game_win_dtor_1008_d965(host, window);
}

/// The original's `GameWin_dtor_1068_d6cb`: module 1068's copy of [`game_win_dtor_1008_d965`].
pub fn game_win_dtor_1068_d6cb(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    game_win_dtor_1008_d965(host, window);
}

/// The original's `EventTable_ctor_1010_2e09`: module 1010's copy of [`event_table_ctor_1008_e46f`].
pub fn event_table_ctor_1010_2e09(table: &mut EventTable) {
    event_table_ctor_1008_e46f(table);
}

/// The original's `EventTable_ctor_1010_f11f`: module 1010's copy of [`event_table_ctor_1008_e46f`].
pub fn event_table_ctor_1010_f11f(table: &mut EventTable) {
    event_table_ctor_1008_e46f(table);
}

/// The original's `EventTable_ctor_1020_b127`: module 1020's copy of [`event_table_ctor_1008_e46f`].
pub fn event_table_ctor_1020_b127(table: &mut EventTable) {
    event_table_ctor_1008_e46f(table);
}

/// The original's `EventTable_ctor_1030_f2dd`: module 1030's copy of [`event_table_ctor_1008_e46f`].
pub fn event_table_ctor_1030_f2dd(table: &mut EventTable) {
    event_table_ctor_1008_e46f(table);
}

/// The original's `EventTable_ctor_1038_8bd9`: module 1038's copy of [`event_table_ctor_1008_e46f`].
pub fn event_table_ctor_1038_8bd9(table: &mut EventTable) {
    event_table_ctor_1008_e46f(table);
}

/// The original's `EventTable_ctor_1040_b3eb`: module 1040's copy of [`event_table_ctor_1008_e46f`].
pub fn event_table_ctor_1040_b3eb(table: &mut EventTable) {
    event_table_ctor_1008_e46f(table);
}

/// The original's `EventTable_ctor_1048_ee5a`: module 1048's copy of [`event_table_ctor_1008_e46f`].
pub fn event_table_ctor_1048_ee5a(table: &mut EventTable) {
    event_table_ctor_1008_e46f(table);
}

/// The original's `EventTable_ctor_1050_963c`: module 1050's copy of [`event_table_ctor_1008_e46f`].
pub fn event_table_ctor_1050_963c(table: &mut EventTable) {
    event_table_ctor_1008_e46f(table);
}

/// The original's `EventTable_ctor_1058_c82f`: module 1058's copy of [`event_table_ctor_1008_e46f`].
pub fn event_table_ctor_1058_c82f(table: &mut EventTable) {
    event_table_ctor_1008_e46f(table);
}

/// The original's `EventTable_ctor_1060_6ca7`: module 1060's copy of [`event_table_ctor_1008_e46f`].
pub fn event_table_ctor_1060_6ca7(table: &mut EventTable) {
    event_table_ctor_1008_e46f(table);
}

/// The original's `EventTable_ctor_1060_8a29`: module 1060's copy of [`event_table_ctor_1008_e46f`].
pub fn event_table_ctor_1060_8a29(table: &mut EventTable) {
    event_table_ctor_1008_e46f(table);
}

/// The original's `EventTable_ctor_1068_e690`: module 1068's copy of [`event_table_ctor_1008_e46f`].
pub fn event_table_ctor_1068_e690(table: &mut EventTable) {
    event_table_ctor_1008_e46f(table);
}

/// The original's `EventTable_dtor_1010_2e4b`: module 1010's copy of [`event_table_dtor_1008_e4b1`].
pub fn event_table_dtor_1010_2e4b(table: &mut EventTable) {
    event_table_dtor_1008_e4b1(table);
}

/// The original's `EventTable_dtor_1010_f0eb`: module 1010's copy of [`event_table_dtor_1008_e4b1`].
pub fn event_table_dtor_1010_f0eb(table: &mut EventTable) {
    event_table_dtor_1008_e4b1(table);
}

/// The original's `EventTable_dtor_1020_b19e`: module 1020's copy of [`event_table_dtor_1008_e4b1`].
pub fn event_table_dtor_1020_b19e(table: &mut EventTable) {
    event_table_dtor_1008_e4b1(table);
}

/// The original's `EventTable_dtor_1030_f31f`: module 1030's copy of [`event_table_dtor_1008_e4b1`].
pub fn event_table_dtor_1030_f31f(table: &mut EventTable) {
    event_table_dtor_1008_e4b1(table);
}

/// The original's `EventTable_dtor_1038_8ff8`: module 1038's copy of [`event_table_dtor_1008_e4b1`].
pub fn event_table_dtor_1038_8ff8(table: &mut EventTable) {
    event_table_dtor_1008_e4b1(table);
}

/// The original's `EventTable_dtor_1040_b42d`: module 1040's copy of [`event_table_dtor_1008_e4b1`].
pub fn event_table_dtor_1040_b42d(table: &mut EventTable) {
    event_table_dtor_1008_e4b1(table);
}

/// The original's `EventTable_dtor_1048_ee26`: module 1048's copy of [`event_table_dtor_1008_e4b1`].
pub fn event_table_dtor_1048_ee26(table: &mut EventTable) {
    event_table_dtor_1008_e4b1(table);
}

/// The original's `EventTable_dtor_1050_9518`: module 1050's copy of [`event_table_dtor_1008_e4b1`].
pub fn event_table_dtor_1050_9518(table: &mut EventTable) {
    event_table_dtor_1008_e4b1(table);
}

/// The original's `EventTable_dtor_1058_c871`: module 1058's copy of [`event_table_dtor_1008_e4b1`].
pub fn event_table_dtor_1058_c871(table: &mut EventTable) {
    event_table_dtor_1008_e4b1(table);
}

/// The original's `EventTable_dtor_1060_70a2`: module 1060's copy of [`event_table_dtor_1008_e4b1`].
pub fn event_table_dtor_1060_70a2(table: &mut EventTable) {
    event_table_dtor_1008_e4b1(table);
}

/// The original's `EventTable_dtor_1060_8a6b`: module 1060's copy of [`event_table_dtor_1008_e4b1`].
pub fn event_table_dtor_1060_8a6b(table: &mut EventTable) {
    event_table_dtor_1008_e4b1(table);
}

/// The original's `EventTable_dtor_1068_e6d2`: module 1068's copy of [`event_table_dtor_1008_e4b1`].
pub fn event_table_dtor_1068_e6d2(table: &mut EventTable) {
    event_table_dtor_1008_e4b1(table);
}
