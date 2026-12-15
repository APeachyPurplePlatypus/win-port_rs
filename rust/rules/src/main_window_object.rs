//! The game's main window object: the main window, its menu and its seven child windows,
//! made together.

use crate::control::Control;
use crate::control_chain::Controls;
use crate::event_table::EventTable;
use crate::far_pointer::FarPointer;
use crate::host::{Drawing, WindowSystem};
use crate::system_objects::{menu_class_ctor, menu_class_dtor};
use crate::window_classes::{
    colony_win_ctor, colony_win_dtor, europe_win_ctor, europe_win_dtor, map_win_ctor, map_win_dtor,
    mini_win_ctor, mini_win_dtor, pedia_win_ctor, pedia_win_dtor, report_win_ctor, report_win_dtor,
    stat_win_ctor, stat_win_dtor, ChildWindowParts, ColonyWindowControls, ColonyWindowParts,
    EuropeWindowControls, EuropeWindowParts, MiniWindowObject, PediaWindowControls,
    PediaWindowObject, ReportWindowParts, StatWindowParts,
};
use crate::window_making::{event_win_ctor_1008_d500, event_win_dtor_1008_d632};
use crate::window_object::Menu;
use crate::window_ref::{EventWindow, Screen};

/// The parts of the main window object, in the order the original's class holds them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MainWindowObject {
    pub screen: Screen,
    pub table: EventTable,
    pub events: EventWindow,
    pub menu: Menu,
    pub map: ChildWindowParts,
    pub mini: MiniWindowObject,
    pub stat: StatWindowParts,
    pub report: ReportWindowParts,
    pub colony: ColonyWindowParts,
    pub europe: EuropeWindowParts,
    pub pedia: PediaWindowObject,
}

/// One of each control of the main window's child windows, in the order the object holds
/// them: the controls themselves while they are made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MainWindowControls<Each> {
    pub map_minimize: Each,
    pub mini_minimize: Each,
    pub stat_minimize: Each,
    pub report_minimize: Each,
    pub report_close: Each,
    pub colony: ColonyWindowControls<Each>,
    pub europe: EuropeWindowControls<Each>,
    pub pedia: PediaWindowControls<Each>,
}

/// The original's `MainWin_ctor`: makes the main window's own parts, its menu and each of
/// its child windows, in the order the object holds them.
pub fn main_win_ctor(window: &mut MainWindowObject, controls: &mut MainWindowControls<Control>) {
    event_win_ctor_1008_d500(&mut window.screen, &mut window.table, &mut window.events);
    menu_class_ctor(&mut window.menu);
    map_win_ctor(&mut window.map, &mut controls.map_minimize);
    mini_win_ctor(&mut window.mini, &mut controls.mini_minimize);
    stat_win_ctor(&mut window.stat, &mut controls.stat_minimize);
    report_win_ctor(
        &mut window.report,
        &mut controls.report_minimize,
        &mut controls.report_close,
    );
    colony_win_ctor(&mut window.colony, &mut controls.colony);
    europe_win_ctor(&mut window.europe, &mut controls.europe);
    pedia_win_ctor(&mut window.pedia, &mut controls.pedia);
}

/// The original's `MainWin_dtor`: lets go of each child window, then of the menu and the
/// main window's own parts, in the opposite order to their making.
pub fn main_win_dtor(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut MainWindowObject,
    addresses: &MainWindowControls<FarPointer>,
) {
    pedia_win_dtor(host, controls, &mut window.pedia, &addresses.pedia);
    europe_win_dtor(host, controls, &mut window.europe, &addresses.europe);
    colony_win_dtor(host, controls, &mut window.colony, &addresses.colony);
    report_win_dtor(
        host,
        controls,
        &mut window.report,
        addresses.report_minimize,
        addresses.report_close,
    );
    stat_win_dtor(host, controls, &mut window.stat, addresses.stat_minimize);
    mini_win_dtor(host, controls, &mut window.mini, addresses.mini_minimize);
    map_win_dtor(host, controls, &mut window.map, addresses.map_minimize);
    menu_class_dtor(host, &window.menu);
    event_win_dtor_1008_d632(host, &mut window.screen, &mut window.table);
}
