//! The game's calls on the system's windows, menus, fonts, keys and mouse and on the events
//! waiting for them reach the system as in the original: the same call, for the same
//! window, with the same values.

use std::collections::VecDeque;

use colonization_rules::about_pictures::{init_letter_sprites, AboutPictures, LETTER_COUNT};
use colonization_rules::advisor_reports::{
    report_win_econ_report2, report_win_econ_report3, report_win_reports_religious,
    report_win_trade_route1,
};
use colonization_rules::backdrop_window::{hide_owner_window, win_hide_1050_6e73, BackdropWindow};
use colonization_rules::bordered_window::{
    popup_box_draw, BORDERED_WIN_DISMISS_1020_665A, BORDERED_WIN_DISMISS_1020_667C,
};
use colonization_rules::building::{
    GREATER_BUILDING_OFFSET, LESSER_BUILDING_OFFSET, NAME_OFFSET as BUILDING_NAME_OFFSET,
};
use colonization_rules::building_arrival::colony_win_do_building_fizzle;
use colonization_rules::carried_goods_row::info_cargo;
use colonization_rules::child_window::{
    map_win_tile_size, map_win_win_pos2_map_pos, MapWindow, OwnMessage, PointedSquare,
};
use colonization_rules::child_window_making::{
    col_child_init_cwin, col_child_init_cwin_nc, col_child_init_cwin_nc_parent,
    col_child_init_cwin_style, col_child_init_cwin_style_nc, col_child_init_cwin_style_ncparent,
    ChildWindowLook, NewChildWindow, COL_CHILD_DRAW_ALL, COL_CHILD_MIN_BUTTON, COL_CHILD_ON_MOVE,
    COL_CHILD_ON_SIZE,
};
use colonization_rules::choice_presses::*;
use colonization_rules::colonist::NAME_OFFSET as SPECIALTY_NAME_OFFSET;
use colonization_rules::colonists_panel::colony_win_draw_colonists;
use colonization_rules::colony::{
    BUILDING_BITS_OFFSET, JOBS_OFFSET, SPECIALTIES_OFFSET, STOCK_OFFSET,
};
use colonization_rules::colony_backdrop::colony_win_load_colony;
use colonization_rules::colony_facts::get_production_cost;
use colonization_rules::colony_ground::colony_win_draw_atree;
use colonization_rules::colony_icon::fort_draw;
use colonization_rules::colony_rows::{colony_win_draw_individual, SLOT_KINDS};
use colonization_rules::colony_site_scores::map_analysis;
use colonization_rules::congress_hall::{show_fathers, show_floor, FatherSeats};
use colonization_rules::congress_report::{report_win_reports_continental, SHOW_FLOOR};
use colonization_rules::construction_menu::colony_win_build_list_add;
use colonization_rules::control::{
    ctl_get_scroll_range, ctl_get_text, ctl_move, ctl_sel_text, listbox_get_text_1050_8d5d,
    msset_eblimit, msset_sbvalue, obj_forward_and_count, set_bar_page, Button, CheckBox, Control,
    EditBox, Hotkey, ImageButton, ImageButtonLook, ListBox, RadioSet, Region, ScrollBar,
};
use colonization_rules::control_chain::{
    controls_invalidate, dialog_win_set_default_control_focus, Controls, MadeControl, MadeControls,
};
use colonization_rules::control_copies::*;
use colonization_rules::control_keys::{dialog_mnemonic, ControlParts};
use colonization_rules::control_look::{
    ControlLook, HEADING_FONT_AT, INFO_LARGE_FONT_AT, INFO_SMALL_FONT_AT, NUMBER_FONT_AT,
    REPORT_FONT_AT, REPORT_SMALL_FONT_AT, SMALL_FONT_AT, TINY_FONT_AT, TITLE_FONT_AT,
};
use colonization_rules::control_making::sedit_box_ctor_1050_89e7;
use colonization_rules::control_release::*;
use colonization_rules::control_setups::*;
use colonization_rules::declaration_signing::declaration_of_independence;
use colonization_rules::desktop_backdrop as popup_backdrop;
use colonization_rules::desktop_backdrop::{close_backdrop, open_backdrop, GAME_PALETTE_AT};
use colonization_rules::dialog_buttons::{CdControlWindow, ChoiceDialog};
use colonization_rules::directions::StepTables;
use colonization_rules::dock_units::europe_win_draw_land_unit;
use colonization_rules::drawing::{Font, Fonts, Port, Sprite};
use colonization_rules::drawn_goods::*;
use colonization_rules::drawn_icons::*;
use colonization_rules::drawn_square::DrawnSquares;
use colonization_rules::drawn_text::*;
use colonization_rules::edge_pictures::init_cloak_sprites;
use colonization_rules::europe_ships::*;
use colonization_rules::event_table::{
    set_on_keydown_after_1050_8544, set_on_lclick_1050_8f80, set_on_rclick_1050_8fb9, Event,
    EventTable, Handler, EVENT_COUNT,
};
use colonization_rules::fancy_text::{
    draw_text_resource, draw_wrapped_text, parse_fancy_text_and_show,
};
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::fathers::{self, FATHER_COUNT};
use colonization_rules::files::DiskFile;
use colonization_rules::game::{
    Game, FORCE_KINDS, GAME_HEADER_BYTES, ICON_SPRITE_COUNT, SITE_COUNT, WOODCUTS_SEEN_OFFSET,
};
use colonization_rules::game_setup_dialogs::{
    customize, customize_init, set_difficulty, set_difficulty_init, set_nation, set_nations_init,
    ChoiceOfOneDialog, ChoiceWindow, CustomizeDialog, DialogPlaces, CUSTOMIZE_LEFT_MOUSE_CLICK,
    CUSTOMIZE_OK_BUTTON_CLICK, SET_DIFFICULTY_LEFT_MOUSE_CLICK, SET_DIFFICULTY_OK_BUTTON_CLICK,
    SET_NATIONS_LEFT_MOUSE_CLICK, SET_NATIONS_OK_BUTTON_CLICK,
};
use colonization_rules::game_window::{
    game_win_redraw, game_win_resize, game_win_resize_port, grport_resize_port,
};
use colonization_rules::hall_of_fame::{
    hall_of_fame, hall_of_fame_with_entry, show_hall_of_fame, FameEntry, FAME_ENTRY_BYTES,
};
use colonization_rules::heap::{held_place_bytes, Heap, HELD_PLACE_BYTES};
use colonization_rules::hidden_terrain::map_win_reveal_hidden_terrain;
use colonization_rules::host::{
    CdPlayer, Drawing, FileSystem, Handlers, Resources, SoundPlayer, SystemControls, TickClock,
    WindowKind, WindowSystem,
};
use colonization_rules::icon_drag::{
    col_child_drag_icon, col_child_drag_icon_move, col_child_drag_icon_mup, IconDrag,
    DRAG_ON_MOUSE_MOVE, DRAG_ON_MOUSE_UP,
};
use colonization_rules::icon_row::IconRowPlace;
use colonization_rules::indian_advisor_report::report_win_reports_indian;
use colonization_rules::king_room::{king_howdy, king_room};
use colonization_rules::list_window::ListWindow;
use colonization_rules::main_screen_layout::{
    main_win_default_desktop, main_win_reset_windows, MainScreenWindow, MainScreenWindows,
    WindowsDrawnAfresh,
};
use colonization_rules::make_list::colony_win_draw_make_list;
use colonization_rules::map::MapSize;
use colonization_rules::map_building::build_map;
use colonization_rules::map_clicks::{
    map_win_left_mouse_down, map_win_right_mouse_click, map_win_track_mouse, MapClickParts,
    MapPointer, PLAIN_CLICK, SEND_TO_SQUARE,
};
use colonization_rules::map_colonies::{draw_colonies, draw_colonies_region, draw_colonies_view};
use colonization_rules::map_making::{blob, blob2, bloop, do_rivers, elevate, island, BrushBounds};
use colonization_rules::map_marker::{draw_marker, map_draw_marker, WITH_THE_PICTURE};
use colonization_rules::map_pictures::{
    draw_neighbor_sprite, draw_terrain_sprite, draw_tile_with_overlays, generate_terrain_sprite,
    generate_terrain_tile, MapArt, MapDrawing, OVERLAYS_PER_SQUARE, OVERLAY_SPRITE_COUNT,
};
use colonization_rules::map_planes::MapPlanes;
use colonization_rules::map_region::{
    generate_terrain_map, generate_terrain_map_region, redraw_map_in_mode,
};
use colonization_rules::map_square::map_draw_square;
use colonization_rules::map_square_wipe::map_draw_tile_rect;
use colonization_rules::map_view::MapCursor;
use colonization_rules::map_window::{
    map_draw_unit_marks, map_win_draw_cursor, map_win_piece_icon_draw, map_win_recenter,
    map_win_reposition, map_win_set_zoom, map_win_show_map, map_win_show_map_all,
    map_win_update_terrain, map_win_update_terrain_all, map_win_zoom_in, map_win_zoom_out,
    recenter_map_on_cursor, show_map, show_map_region, update_terrain, MapWindowObject,
    MapWindowParts, MAP_WINDOW_OBJECT,
};
use colonization_rules::menu_items::{freeze_menus, start_cheat};
use colonization_rules::mini_window::{
    mini_win_left_mouse_click, mini_win_right_mouse_click, MiniMapLayout, MiniWindowParts,
};
use colonization_rules::modal_loop::{event_win_modal, ModalWindow};
use colonization_rules::music_window::cdcontrol_win_button_proc;
use colonization_rules::nation::{
    NationControl, NATION_TEXT_RECORD_BYTES, START_COLUMN_OFFSET, START_ROW_OFFSET,
};
use colonization_rules::opening::*;
use colonization_rules::opening_credits::*;
use colonization_rules::opening_monsters::*;
use colonization_rules::opening_pages::{build_check, show_ship};
use colonization_rules::opening_ship::opening_do_ship;
use colonization_rules::opening_tick::opening_timer_proc;
use colonization_rules::orders_menu::{
    main_win_menu_release_orders, main_win_right_mouse_click, ORDER_COUNT,
};
use colonization_rules::palette_chart::draw_palette_chart;
use colonization_rules::pedia_articles::{
    pedia_win_do_buildings_article, pedia_win_do_cargo_article, pedia_win_do_fathers_article,
    pedia_win_do_job_article, pedia_win_do_terrain_article,
};
use colonization_rules::pedia_entries::{pedia_win_add_string, PediaEntries};
use colonization_rules::pedia_index::pedia_win_fill_list_area;
use colonization_rules::pedia_window::{
    pedia_win_done, pedia_win_init, pedia_win_init_default, pedia_win_on_okclick, NewPediaWindow,
    PediaWindowParts, PEDIA_WIN_ON_OKCLICK,
};
use colonization_rules::picture_highlight::{draw_sprite_square, key_click, redraw_sprite_square};
use colonization_rules::picture_preloading::preload_pictures;
use colonization_rules::placement_handlers::{
    col_child_draw_all, col_child_min_button, col_child_on_move, col_child_on_size,
    main_win_on_move, main_win_on_size,
};
use colonization_rules::popup::{
    popup_button_x_size, popup_button_y_size, popup_done, popup_edit_y_size, popup_get_edit_text,
    popup_get_first_edit_text, popup_item_y_size, popup_set_font, Popup, PopupWindow, PouredLine,
    PouredLines, ANSWERED_FLAG, BUTTON_SLOTS, POURED_LINE_SLOTS,
};
use colonization_rules::popup_background::popup_fill_area;
use colonization_rules::popup_clearing::popup_clear;
use colonization_rules::popup_clicks::{button_click, radio_double_click};
use colonization_rules::popup_closing::{popup_close, LEAVES_WINDOW_FLAG};
use colonization_rules::popup_controls::{
    popup_make_controls, BUTTON_CLICK, CONTROLS_MADE_FLAG, RADIO_DOUBLE_CLICK, SPRITE_CLICK,
};
use colonization_rules::popup_king::draw_kingo;
use colonization_rules::popup_lists::{
    clear_list_bit_1, clear_list_bit_2, list_find_by_field6, popup_button, popup_check, popup_edit,
    popup_find_item, popup_get_check, popup_grey, popup_hilite, popup_item, popup_set_active,
    popup_set_check, popup_set_heap, popup_set_list, popup_set_title, popup_sprite, popup_string,
    ITEM_ID, ITEM_NEXT, ITEM_TEXT, LINE_FLAGS, LINE_NEXT, LINE_TEXT, PICTURE_AREA, PICTURE_ID,
    PICTURE_NEXT, PICTURE_PREVIOUS,
};
use colonization_rules::popup_making::popup_ctor;
use colonization_rules::popup_portrait::{popup_draw_dude, NO_PORTRAIT};
use colonization_rules::popup_sizing::{popup_compute_size, ICON_SPRITES_AT, SIZED};
use colonization_rules::popup_window::{
    popup_make_window, KEY_CLICK, POPUP_WINDOW_OBJECT, PORT_UPDATE, WINDOW_MADE,
};
use colonization_rules::port_setup::*;
use colonization_rules::poured_text::{popup_string_pour_calculate, popup_string_pour_draw};
use colonization_rules::prefs_file::{
    game_prefs_ctor, game_prefs_dtor, game_prefs_load_prefs, game_prefs_save_prefs,
};
use colonization_rules::production_panel::colony_win_draw_production;
use colonization_rules::random::RandomGenerator;
use colonization_rules::record::write_i16;
use colonization_rules::region_numbering::map_find_continents;
use colonization_rules::report_closing::*;
use colonization_rules::route::set_dest;
use colonization_rules::row_wipe::{do_fizzle, wipe_rows, Wipe, WipePass};
use colonization_rules::saved_game::{save_game, SAVE_MAGIC, SAVE_MAGIC_END, SAVE_VERSION};
use colonization_rules::saved_game_loading::load_game_file;
use colonization_rules::score_report::report_win_score;
use colonization_rules::screen_area::{in_rect, Point, Rect, ScreenBox};
use colonization_rules::screen_labels::{europe_remove_label, label_remove_label};
use colonization_rules::screen_titles::{
    colony_win_draw_title, colony_window_draw_status, europe_redraw_status, europe_win_draw_title,
};
use colonization_rules::screen_windows::{
    colony_win_close, colony_win_done, colony_win_on_okclick, colony_win_timer_proc,
    europe_win_close, europe_win_done, europe_win_europe_show_big, europe_win_load_europe,
    europe_win_on_okclick, ColonyWindow, EuropeWindow, ScreenPicture,
};
use colonization_rules::scroll_bar_setup::{scrollbar_init, ScrollBarSetup};
use colonization_rules::sheet_pictures::init_sprites;
use colonization_rules::sprite_drag::{dispatch_click, drag_sprite};
use colonization_rules::sprite_sheet::{sprite_extract_from_sheet, SheetPlace};
use colonization_rules::super_window::{
    super_win_execute, super_win_go_away, super_win_init, SUPER_WIN_KEY_DOWN,
    SUPER_WIN_LEFT_MOUSE_DOWN, SUPER_WIN_RIGHT_MOUSE_DOWN,
};
use colonization_rules::system_object_copies::*;
use colonization_rules::system_objects::*;
use colonization_rules::system_resources::{ResourceKind, ResourceRef};
use colonization_rules::tagged_text::do_fancy_text;
use colonization_rules::terrain::{
    DEFENCE_OFFSET as TERRAIN_DEFENCE_OFFSET, MOVEMENT_OFFSET as TERRAIN_MOVEMENT_OFFSET,
    NAME_OFFSET as TERRAIN_NAME_OFFSET, TERRAIN_FACTS_RECORD_BYTES,
    YIELDS_OFFSET as TERRAIN_YIELDS_OFFSET,
};
use colonization_rules::terrain_square::generate_terrain;
use colonization_rules::text::TextPool;
use colonization_rules::title_bar::{col_child_draw_non_client, col_child_draw_title_bar};
use colonization_rules::trade_route_background::report_win_trade_route2;
use colonization_rules::unit::{Orders, Unit, UnitKind, OWNER_AND_FLAGS_OFFSET};
use colonization_rules::unit_piece::{piece_draw, piece_draw_noport, piece_init};
use colonization_rules::unit_table::UNIT_TABLE_CAPACITY;
use colonization_rules::vlist::VList;
use colonization_rules::water_pictures::init_water_sprites;
use colonization_rules::window_caption::*;
use colonization_rules::window_classes::*;
use colonization_rules::window_making::*;
use colonization_rules::window_making_copies::*;
use colonization_rules::window_marks::{
    set_done_flag_1008_b362, work_buffer_dismiss_handler, OPENING_DISMISS_1040_7D80,
    OPENING_DISMISS_1040_7D94, SET_DONE_FLAG_1008_B362, SET_DONE_FLAG_1008_B37C,
};
use colonization_rules::window_object::{
    build_movie_window_1060_a56b, build_movie_window_1060_a5ef, build_window_owned,
    call_handler_slot_1894, call_relayout_handler, call_repaint_handler, col_child_center,
    col_child_extract_sprite, col_child_resize_cwin, cursor_load, eventwin_set_menu, menu_init,
    menu_insert_1048_e260, menu_insert_auto, port_release_capture, port_set_capture, screen_init,
    screen_set_ctable, set_hpage, set_vpage, track_popup_submenu, track_popup_submenu_1038_e2b5,
    win_clamp_client_size, win_client_height_1048_e5aa, win_client_width_1048_e585,
    win_minimize_of, win_move_to_1048_d7e4, win_redraw_menu_bar, win_redraw_menu_bar_1008_d7b3,
    win_select_palette_1060_b07f, win_set_client_size_1060_aecf, win_set_cursor_1038_e30a,
    win_set_cursor_1060_6275, ChildWindow, Cursor, DialogWindow, GameWindow, Menu, ReportButtons,
    ReportWindow, WindowMaking,
};
use colonization_rules::window_placement::{
    game_prefs_default, GamePrefs, Placement, MOST_PLACEMENTS,
};
use colonization_rules::window_ref::{
    event_win_end_modal, set_event_window, ColorTable, EventWindow, Screen, WindowRef,
    MAIN_WINDOW_OBJECT, REPORT_WINDOW_DIALOG,
};
use colonization_rules::window_release::*;
use colonization_rules::window_system::*;
use colonization_rules::woodcut_showing::{woodcut, woodcut_show};
use colonization_rules::work_buffer::{show_work_buffer_dialog, WORK_BUFFER_DISMISS_HANDLER};
use original_check::controls::{
    button_bytes, control_bytes, filled_button, filled_control, filled_image_button,
    filled_scroll_bar, image_button_bytes, scroll_bar_bytes,
};
use original_check::drawing_ports::{area_bytes, filled_port, port_bytes};
use original_check::{assert_matches_original, pattern_byte};

/// Matches `oracle/groups/window_system.c`.
const TITLE_BYTES: usize = 16;
const NOTED_CALLS: usize = 160;
/// What the music group's stand-in for the disc player answers when asked to play a track.
const TRACK_PLAYED_ANSWER: i32 = 1;
const LISTED_WINDOWS: [i16; 8] = [300, 301, 302, 303, 304, 305, 306, 307];

#[derive(Clone, Copy)]
enum SystemCall {
    DoAllTasks = 1,
    DoTask,
    FlushInput,
    WaitTicks,
    ShowWindow,
    HideWindow,
    SetFocus,
    CenterWindow,
    EnableWindow,
    SetBackground,
    SetWindowTitle,
    ValidateRect,
    DisposeWindow,
    SetWindowIcon,
    SetDragHeight,
    IsWindowMinimized,
    ShowControl,
    HideControl,
    InvalidateControl,
    SubMenu,
    DeleteMenuItem,
    EnableMenuItem,
    IsKeyPressed,
    MousePosition,
    WaitMouseButton,
    ScrollRange,
    TextLength,
    LineHeight,
    DesktopSize,
    IsLeftButtonDown,
    IsWindowMaximized,
    MaximizeWindow,
    RestoreWindow,
    FitWindow,
    ParentSize,
    WindowSize,
    SetCursor,
    SetCursorById,
    SetMenuItemText,
    SetScrollBarRange,
    CopyFromPort,
    CopyOntoScreen,
    FocusAtOrAfter,
    HandlerCalled,
    SetScrollBarPlace,
    MoveControl,
    SetWindowMenu,
    ShowMenuBar,
    SetClientSize,
    SetWindowCursor,
    ClientHeight,
    ClientWidth,
    MinimizeWindow,
    MoveWindow,
    CaptureMouse,
    ReleaseMouse,
    DrawMenuBar,
    InitMenu,
    LoadCursor,
    InsertMenuItem,
    InsertMenuItemNextId,
    TrackPopupMenu,
    ScrollBarRange,
    SetTextColor,
    DrawText,
    FillArea,
    DrawLine,
    DrawSprite,
    DrawSpriteShape,
    SetSpriteScale,
    CopyOntoPort,
    DrawRect,
    FrameInfoRect,
    KeepCursor,
    SelectPalette,
    SetEditLimit,
    InitPort,
    InitPortSized,
    CopyWindowText,
    InitScrollBar,
    ExtractSprite,
    InitRegion,
    InitCheckBox,
    InitEditBox,
    InitListBox,
    SetControlText,
    TextRowArea,
    LoadPicture,
    DisposePort,
    InitImageButton,
    SyncPortColors,
    BuildRadioButtons,
    CopyListLine,
    AddListLine,
    CopyPickedListLine,
    /// Noted only here: the oracle's stand-in for the disc player is the music group's, so
    /// a test that compares a track played takes these notes out and compares them itself.
    PlayCdTrack,
    SetClip,
    ResetClip,
    GetSpriteScale,
    FillPort,
    CopySpriteOnto,
    ChangeSpriteColor,
    SetHotSpot,
    GetClip,
    CopySpriteOntoAt,
    InitSpriteSized,
    DrawRaisedRect,
    TypeFont,
    TextHeight,
    ReleaseFont,
    DestroyCursor,
    DestroyMenu,
    AppendMenuItem,
    AppendSubMenuItem,
    DeleteMenuItemById,
    CloseControl,
    DisposeButton,
    DisposeCheckBox,
    DisposeRegion,
    ReleaseScrollBar,
    ReleaseEditBox,
    ReleaseListBox,
    ReleaseImageButton,
    InitButton,
    InitSprite,
    DisableParent,
    EnableParent,
    OpenCurtain,
    CurtainUncovers,
    FillGamePalette,
    DisposeRadioButtons,
    IsRightButtonDown,
    CreateWindow,
    AttachObject,
    CreateFilmWindow,
    SubclassWindow,
    HideMenuBar,
    SubclassDialog,
    SubclassPort,
    CopyPaletteColors,
    MakePalette,
    DeletePalette,
    GetHotSpot,
    WipeRowsPass,
    SetPixel,
    LockPort,
    UnlockPort,
    PauseCd,
    UnpauseCd,
    OpenCdTray,
    CloseCdTray,
    PushButton,
    ClickCheckBox,
    ClickRadioButton,
    SetGamePaletteColor,
    LoadGamePalette,
}

/// Matches `oracle/groups/window_system.c`: the handle of the palette the system makes for a
/// colour table.
const MADE_PALETTE: u16 = 0x2e71;

/// Matches `oracle/groups/window_system.c`: where the mouse goes in the scripted tasks of a
/// drag, from the corner of the window's frame, and how many tasks end a drag that never
/// would.
const DRAG_MOVES: [(i16, i16); 3] = [(40, 30), (-5, 3), (-3, 21)];
const MOST_DRAG_TASKS: usize = 8;

fn drag_move_from_the_corner(window: &ChildWindowParts, script_step: usize) -> (i16, i16) {
    let (across, down) = DRAG_MOVES[script_step];
    let corner = window.frame.rect;
    (
        corner.left.wrapping_add(across),
        corner.top.wrapping_add(down),
    )
}

/// Has the window's event handled as the oracle does, with the window as the one whose
/// event it is.
fn handle_the_drag_event(
    game: &mut Game,
    window: &mut ChildWindowParts,
    handle: impl FnOnce(&mut Game, &mut ChildWindowParts),
) {
    game.event_window = window.window.screen.window;
    handle(game, window);
    game.event_window = WindowRef::NONE;
}

/// A colour table of a palette, made with no seed and holding no memory.
fn colors_of_palette(palette: u16) -> ColorTable {
    ColorTable {
        palette,
        ..ColorTable::default()
    }
}

/// Matches `oracle/groups/window_system.c`.
const BYTES_OF_A_COLOR: usize = 3;

/// Matches `oracle/groups/window_system.c`: a byte the system copies from a palette.
fn copied_color_byte(palette: u16, first: i16, place: usize) -> u8 {
    (palette as u8)
        .wrapping_add((first as u8).wrapping_mul(BYTES_OF_A_COLOR as u8))
        .wrapping_add(place as u8)
}

/// The oracle's sum of the bytes of colours: each byte added to 31 times the sum before it.
fn sum_of_colors(color_bytes: &[u8]) -> i16 {
    color_bytes.iter().fold(0u16, |sum, byte| {
        sum.wrapping_mul(31).wrapping_add(u16::from(*byte))
    }) as i16
}

/// One call on the system, as the oracle's stand-ins note it.
struct NotedCall {
    call: SystemCall,
    window: WindowRef,
    numbers: [i16; 3],
    long_number: u32,
    title: [u8; TITLE_BYTES],
    area: Option<Rect>,
}

impl NotedCall {
    fn of(call: SystemCall, window: WindowRef) -> NotedCall {
        NotedCall {
            call,
            window,
            numbers: [0; 3],
            long_number: 0,
            title: [0; TITLE_BYTES],
            area: None,
        }
    }
}

const NOTED_CALL_BYTES: usize = 1 + 4 + 3 * 2 + 4 + TITLE_BYTES + 1 + 4 * 2;

fn extend_with_edges(bytes: &mut Vec<u8>, area: Rect) {
    for edge in [area.left, area.top, area.right, area.bottom] {
        bytes.extend(edge.to_le_bytes());
    }
}

fn extend_with_noted_call(bytes: &mut Vec<u8>, noted: &NotedCall) {
    const NO_AREA: Rect = Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    bytes.push(noted.call as u8);
    bytes.extend(noted.window.0.to_le_bytes());
    for number in noted.numbers {
        bytes.extend(number.to_le_bytes());
    }
    bytes.extend(noted.long_number.to_le_bytes());
    bytes.extend(noted.title);
    bytes.push(u8::from(noted.area.is_some()));
    extend_with_edges(bytes, noted.area.unwrap_or(NO_AREA));
}

/// A system that notes each call made on it and answers with what it was given to answer.
struct NotingSystem {
    calls: Vec<NotedCall>,
    answer: u32,
    /// How much longer than the answer a text is for each of its letters.
    letter_width: i16,
    desktop: Rect,
    pair: (i16, i16),
    /// How far into its track the music is, in minutes and seconds, where that is known.
    music_time: Option<(i16, i16)>,
    /// What the system answers for a maximized window, where that is not `answer`.
    maximized: Option<i16>,
    /// What the system gives for a window's size, where that is not `desktop`.
    window_size: Option<Rect>,
    /// How often memory was held.
    memory_locks: u8,
    files: NotedFileCalls,
    /// How often the disc was stopped.
    cd_closings: i16,
    /// How often the hold on memory was let go of.
    memory_unlocks: u8,
    /// How wide each picture loaded from its number is, where a runner gives them a width,
    /// as the right of their area.
    picture_widths: Option<fn(i16) -> i16>,
    /// How high each such picture is, as the bottom of its area, where a runner gives them a
    /// height too: their bounds are then as wide and as high, from the number at their left
    /// edge.
    picture_heights: Option<fn(i16) -> i16>,
    /// Whether the ports the system makes are given rows: `MADE_PORT_ROWS` over an area and
    /// `SIZED_PORT_ROWS` over a width and a height.
    made_ports_get_rows: bool,
    /// Whether a picture cut out of a port is marked with which cut it was: the left edge of
    /// its bounds becomes how many pictures have been cut, this one included.
    marks_cut_pictures: bool,
    disc: DiscPlayer,
    /// Where the mouse is at each look while a runner holds the button down, as the
    /// oracle's `mouse_script` gives them: the button comes up once no looks are left.
    mouse_looks: Option<VecDeque<(i16, i16)>>,
    /// The button clicked in a dialog that sets a game up once as many tasks as the answer
    /// says have been handled.
    clicked_button: i16,
    /// The object whose controls a focus given is noted by, as their distance into it,
    /// where they are not those of the chain of the focus cases.
    focus_object: Option<WindowRef>,
}

/// The player of the disc as the music group's stand-ins have it: the tracks it counts and
/// how many calls were made on it and on the player of sounds.
#[derive(Default)]
struct DiscPlayer {
    track_count: i16,
    player_calls: i16,
}

/// The calls on files as `oracle/groups/files.c` notes them: which was the last, how many
/// were made, the bytes the last read or write was handed and the name the last opened
/// file was given, and what the system answers each.
#[derive(Default)]
struct NotedFileCalls {
    answer: i32,
    last_call: u8,
    calls_made: u8,
    byte_count: i32,
    name: [u8; FILE_NAME_BYTES],
    bytes: [u8; FILE_BUFFER_BYTES],
    script: Option<ReadScript>,
    /// Every byte written, as `collect_writes_into` gathers them.
    written: Vec<u8>,
    /// The offset the file was last moved to.
    offset: i32,
    /// The lines of text served, as `serve_text_lines` in `oracle/groups/text_lines.c`
    /// serves them.
    text_lines: Option<TextLineScript>,
}

/// Lines of a file of text served in turn, each with what the reader answers, as the text
/// lines group's stand-in serves them: past the last it answers nought with an empty line.
/// The reader notes the handle and the most it was last given.
#[derive(Default)]
struct TextLineScript {
    lines: Vec<(i16, Vec<u8>)>,
    reads_asked: i16,
    noted_handle: i16,
    noted_most: i16,
}

impl TextLineScript {
    fn serve(&mut self, file: &DiskFile, line: &mut [u8], most: i16) -> i16 {
        self.noted_handle = file.handle;
        self.noted_most = most;
        let read_number = self.reads_asked as usize;
        self.reads_asked += 1;
        let Some((answer, text)) = self.lines.get(read_number) else {
            line[0] = 0;
            return 0;
        };
        line[..text.len()].copy_from_slice(text);
        line[text.len()] = 0;
        *answer
    }

    /// The reads asked, the handle and the most the reader was last given.
    fn what_the_reader_was_given(&self) -> Vec<u8> {
        [self.reads_asked, self.noted_handle, self.noted_most]
            .into_iter()
            .flat_map(i16::to_le_bytes)
            .collect()
    }
}

/// Reads served in turn from a file's bytes, as `serve_reads_from` in
/// `oracle/groups/files.c` serves them: unnoted, and the read numbered `failing_read`
/// failing.
#[derive(Default)]
struct ReadScript {
    bytes: Vec<u8>,
    failing_read: i16,
    /// Whether the read that fails fills its buffer all the same, as `fill_the_failing_read`
    /// has it.
    failing_read_fills: bool,
    reads_asked: i16,
    position: usize,
}

impl ReadScript {
    fn serve(&mut self, buffer: &mut [u8]) -> i16 {
        let read_number = self.reads_asked;
        self.reads_asked += 1;
        if read_number == self.failing_read && !self.failing_read_fills {
            return 0;
        }
        let end = self.position + buffer.len();
        buffer.copy_from_slice(&self.bytes[self.position..end]);
        self.position = end;
        i16::from(read_number != self.failing_read)
    }
}

/// Match `oracle/groups/files.c`.
const FILE_NAME_BYTES: usize = 16;
const FILE_BUFFER_BYTES: usize = 16;
const FIRST_BYTE_READ: u8 = 0xa0;
const OPEN_FILE_CALL: u8 = 1;
const CREATE_FILE_CALL: u8 = 2;
const CLOSE_FILE_CALL: u8 = 3;
const READ_FILE_CALL: u8 = 4;
const WRITE_FILE_CALL: u8 = 5;
const SEEK_FILE_CALL: u8 = 6;
const FILE_SIZE_CALL: u8 = 7;

impl NotedFileCalls {
    fn note(&mut self, call: u8) {
        self.last_call = call;
        self.calls_made += 1;
    }

    fn note_name(&mut self, name: &[u8]) {
        let first_letters = &name[..name.len().min(FILE_NAME_BYTES - 1)];
        self.name[..first_letters.len()].copy_from_slice(first_letters);
    }

    fn extend_with_noted(&self, bytes: &mut Vec<u8>) {
        const IS_THE_FILES_OWN_FILE: u8 = 0;
        const UNUSED: u8 = 0;
        bytes.extend([
            self.last_call,
            IS_THE_FILES_OWN_FILE,
            self.calls_made,
            UNUSED,
        ]);
        bytes.extend(self.byte_count.to_le_bytes());
        bytes.extend(self.offset.to_le_bytes());
        bytes.extend(self.name);
        bytes.extend(self.bytes);
    }
}

/// Matches the files group's stand-ins as `answer_file_calls_with` sets them.
impl FileSystem for NotingSystem {
    fn open_file(&mut self, name: &[u8], file: &mut DiskFile) -> i16 {
        self.files.note(OPEN_FILE_CALL);
        self.files.note_name(name);
        *file = DiskFile::default();
        self.files.answer as i16
    }

    fn create_file(&mut self, name: &[u8], file: &mut DiskFile) -> i16 {
        self.files.note(CREATE_FILE_CALL);
        self.files.note_name(name);
        *file = DiskFile::default();
        self.files.answer as i16
    }

    fn close_file(&mut self, file: &mut DiskFile) -> i16 {
        self.files.note(CLOSE_FILE_CALL);
        *file = DiskFile::default();
        self.files.answer as i16
    }

    fn read_file(&mut self, _: &DiskFile, buffer: &mut [u8]) -> i16 {
        if let Some(script) = &mut self.files.script {
            return script.serve(buffer);
        }
        self.files.note(READ_FILE_CALL);
        self.files.byte_count = buffer.len() as i32;
        for (position, byte) in buffer.iter_mut().enumerate() {
            *byte = FIRST_BYTE_READ.wrapping_add(position as u8);
        }
        self.files.answer as i16
    }

    fn write_file(&mut self, _: &DiskFile, bytes: &[u8]) -> i16 {
        self.files.written.extend_from_slice(bytes);
        self.files.note(WRITE_FILE_CALL);
        self.files.byte_count = bytes.len() as i32;
        let first_bytes = &bytes[..bytes.len().min(FILE_BUFFER_BYTES)];
        self.files.bytes[..first_bytes.len()].copy_from_slice(first_bytes);
        self.files.answer as i16
    }

    fn seek_file(&mut self, _: &DiskFile, offset: i32) -> i16 {
        self.files.note(SEEK_FILE_CALL);
        self.files.offset = offset;
        self.files.answer as i16
    }

    fn file_size(&mut self, _: &DiskFile) -> i32 {
        self.files.note(FILE_SIZE_CALL);
        self.files.answer
    }

    fn read_text_line(&mut self, file: &DiskFile, line: &mut [u8], most: i16) -> i16 {
        let script = self.files.text_lines.as_mut();
        script
            .expect("a routine that reads lines of text is served them")
            .serve(file, line, most)
    }
}

/// Matches `serve_named_texts` as the runners of HallOfFame, woodcut_show and KingRoom in
/// `oracle/groups/window_system.c` set it: each text served as the resource of its number,
/// counted from one.
const SERVED_TEXTS: [(&[u8], &[u8]); 73] = [
    (b"INDEPENDENT", b"Republica\nFreeState\nUnion\nLiberty\n"),
    (
        b"WOODCUT",
        b"THE NEW WORLD\nA\n  FIRST  COLONY \nMEETING_THE NATIVES\nAB\nTHE KING DEMANDS GOLD FROM ALL\nB\nC\nD\nE\nF\nG\nH\nI\nJ\nK\nL\n",
    ),    (
        b"VICEROY",
        b"His Majesty\ngreets you\nunread\nViceroy\nThe Regent\nunread\nfor the\nunread\nshall_rule\n  long  \nand wisely\n",
    ),
    (
        b"VICEROY2",
        b"Their Highnesses\ngreet you\nunread\nViceroy\nThe Stadtholder\nunread\nfor the\nunread\nshall\n\nnever read\n",
    ),
    (b"KINGLOSE", b"Traitors\n  all  \nfall\n"),
    (b"KINGWIN", b"Very well\nThen\nunread\nGo\nfree\n\nnever read\n"),
    (b"FANCY", b"Plain words\0"),
    (
        b"PEDIA_LONG",
        b"A {highlighted} word} and \xf9an indent^ then a line that wraps\0",
    ),
    (b"EMPTY", b"\0"),
    (
        b"PEDIA",
        b"Cargo\nUnits\nTerrain\nJobs\nBuildings\nFounding Father\nConcepts\n",
    ),
    (b"FATHER0", b"First words\0"),
    (b"FATHER1", b"{One} more\0"),
    (b"FATHER2", b"^Two\0"),
    (b"FATHER7", b"Seven and a half\0"),
    (b"FATHER8", b"Eight\0"),
    (b"FATHER9", b"Nine^Lines\0"),
    (b"FATHER22", b"Twenty two\0"),
    (b"FATHER23", b"\0"),
    (b"FATHER24", b"Last of all\0"),
    (b"CARGO0", b"Food feeds\0"),
    (b"CARGO2", b"Tobacco^grows\0"),
    (b"CARGO6", b"{Ore} is dug\0"),
    (b"CARGO7", b"Silver\0"),
    (b"CARGO8", b"Horses breed\0"),
    (b"CARGO11", b"\0"),
    (b"CARGO13", b"Trade goods come from Europe\0"),
    (b"CARGO14", b"Tools\0"),
    (b"CARGO19", b"Past the goods\0"),
    (b"JOB0", b"Farmers farm\0"),
    (b"JOB3", b"{Cotton} planter\0"),
    (b"JOB8", b"Fish^and more fish\0"),
    (b"JOB10", b"Tobacco\0"),
    (b"JOB13", b"Hammers\0"),
    (b"JOB16", b"\0"),
    (b"JOB17", b"Bells ring\0"),
    (b"JOB18", b"The last that makes\0"),
    (b"JOB19", b"Makes nothing\0"),
    (b"JOB26", b"Twenty six\0"),
    (b"JOB27", b"Converts\0"),
    (b"BUILDING0", b"A stockade\0"),
    (b"BUILDING3", b"{Armory} works\0"),
    (b"BUILDING5", b"Five^lines\0"),
    (b"BUILDING12", b"Large text\0"),
    (b"BUILDING13", b"\0"),
    (b"BUILDING14", b"Large too\0"),
    (b"BUILDING15", b"Docks\0"),
    (b"BUILDING16", b"No picture\0"),
    (b"BUILDING31", b"No picture either\0"),
    (b"BUILDING41", b"The last\0"),
    (b"TERRAIN0", b"Tundra\0"),
    (b"TERRAIN1", b"{Desert} sands\0"),
    (b"TERRAIN3", b"Three\0"),
    (b"TERRAIN8", b"Boreal^forest\0"),
    (b"TERRAIN9", b"\0"),
    (b"TERRAIN15", b"Fifteen\0"),
    (b"TERRAIN16", b"Sixteen\0"),
    (b"TERRAIN17", b"Seventeen\0"),
    (b"TERRAIN23", b"Twenty three\0"),
    (b"TERRAIN24", b"Arctic\0"),
    (b"TERRAIN25", b"Ocean\0"),
    (b"TERRAIN26", b"Sea lane\0"),
    (b"TERRAIN27", b"Mountains\0"),
    (b"TERRAIN28", b"Hills\0"),
    (b"BUILD1", b"The credits\n"),
    (b"BUILD2", b"You are\nunread\n"),
    (b"BUILD3", b"Sailing from\nfor riches\n"),
    (b"BUILD4", b"By order of\nthe crown\n, go\n"),
    (b"BUILD5", b"A plain page\n"),
    (b"BUILD6", b"Another page\n"),
    (b"BUILD7", b"For the glory of\n"),
    (b"BUILD8", b"Page eight\n"),
    (b"BUILD9", b"Page nine\nunread\n"),
    (b"BUILD10", b"The last page\n"),
];

fn served_text(resource: u32) -> &'static [u8] {
    SERVED_TEXTS[resource as usize - 1].1
}

impl Resources for NotingSystem {
    fn resource(&mut self, _: &ResourceKind, _: i16) -> ResourceRef {
        unreachable!("no routine checked here finds a resource by number")
    }

    fn named_resource(&mut self, _: &ResourceKind, name: &mut [u8]) -> ResourceRef {
        let name_length = name
            .iter()
            .position(|letter| *letter == 0)
            .unwrap_or(name.len());
        SERVED_TEXTS
            .iter()
            .position(|(served_name, _)| &name[..name_length] == *served_name)
            .map_or(ResourceRef::NONE, |place| ResourceRef(place as u32 + 1))
    }

    fn lock_resource(&mut self, resource: ResourceRef) -> FarPointer {
        FarPointer(resource.0)
    }

    fn unlock_resource(&mut self, _: ResourceRef) {}

    fn release_resource(&mut self, _: ResourceRef) {}

    fn resource_size(&mut self, resource: ResourceRef) -> u32 {
        served_text(resource.0).len() as u32
    }

    fn copy_resource_bytes(&mut self, held_at: FarPointer, into: &mut [u8]) {
        into.copy_from_slice(&served_text(held_at.0)[..into.len()]);
    }

    fn open_resource_file(&mut self, _: &[u8]) -> i16 {
        unreachable!("no routine checked here opens a file of resources")
    }

    fn close_resource_file(&mut self, _: i16) {
        unreachable!("no routine checked here closes a file of resources")
    }
}

impl NotingSystem {
    fn note(&mut self, call: SystemCall, window: WindowRef) -> &mut NotedCall {
        self.calls.push(NotedCall::of(call, window));
        self.calls.last_mut().expect("a call was just noted")
    }

    fn note_text(&mut self, call: SystemCall, window: WindowRef, text: &[u8]) -> &mut NotedCall {
        let first_letters = &text[..text.len().min(TITLE_BYTES - 1)];
        let noted = self.note(call, window);
        noted.title[..first_letters.len()].copy_from_slice(first_letters);
        noted
    }
}

impl NotingSystem {
    /// Matches the oracle's stand-ins: a picture is noted by the left edge of its bounds,
    /// and the area drawn on is given as nothing.
    fn note_picture(
        &mut self,
        call: SystemCall,
        sprite: &Sprite,
        port: &Port,
        numbers: [i16; 3],
    ) -> Rect {
        let noted = self.note(call, port.window);
        noted.numbers = numbers;
        noted.long_number = sprite.bounds.left as u32;
        Rect::default()
    }
}

impl WindowSystem for NotingSystem {
    fn do_all_tasks(&mut self) {
        self.note(SystemCall::DoAllTasks, WindowRef::NONE);
    }

    fn do_task(&mut self) -> i16 {
        self.note(SystemCall::DoTask, WindowRef::NONE);
        self.answer as i16
    }

    /// Matches the oracle's runners of modal loops: each task is noted with the game's
    /// modal window, and once as many tasks as the answer says have been handled, a handler
    /// ends both the window's loop and the game's modal wait.
    fn do_modal_task(&mut self, game: &mut Game, window: &mut impl ModalWindow) -> i16 {
        self.note(SystemCall::DoTask, WindowRef::NONE).long_number = game.modal_window.0;
        let tasks_handled = self
            .calls
            .iter()
            .filter(|noted| noted.call as u8 == SystemCall::DoTask as u8)
            .count();
        if tasks_handled == self.answer as usize {
            event_win_end_modal(game, window.events());
            game.is_modal_done = true;
        }
        self.answer as i16
    }

    /// Matches the oracle's runners of KingRoom and show_work_buffer_dialog: each task is
    /// noted with which of the window's and the backdrop's handlers send the window away,
    /// and whether closing the window sends the work buffer away. Once as many tasks as the
    /// answer says have been handled, the window is closed where that sends the work buffer
    /// away, and otherwise a handler says the dialog is done.
    fn do_dialog_task(&mut self, game: &mut Game, table: &EventTable) -> i16 {
        let backdrop_sends_away = match game.backdrop {
            Some(backdrop) if game.backdrop_window != WindowRef::NONE => {
                sends_away_on_click_or_key(&backdrop.table)
            }
            _ => 0,
        };
        let closing_sends_away =
            table.handlers[Event::Close as usize] == WORK_BUFFER_DISMISS_HANDLER;
        let noted = self.note(SystemCall::DoTask, WindowRef::NONE);
        noted.numbers = [
            sends_away_on_click_or_key(table),
            backdrop_sends_away,
            i16::from(closing_sends_away),
        ];
        let tasks_handled = self
            .calls
            .iter()
            .filter(|noted| noted.call as u8 == SystemCall::DoTask as u8)
            .count();
        if tasks_handled == self.answer as usize {
            if closing_sends_away {
                work_buffer_dismiss_handler(game);
            } else {
                set_done_flag_1008_b362(game);
            }
        }
        self.answer as i16
    }

    /// Matches the oracle's runner of the dialogs that set a game up: each task is noted
    /// with which of the dialog's handlers its left button going down and its two buttons
    /// call. Once as many tasks as the answer says have been handled, the dialog is the
    /// window whose event is being handled while the button clicked is.
    fn do_choice_task(&mut self, game: &mut Game, dialog: &mut impl ChoiceWindow) -> i16 {
        let parts = dialog.parts();
        let handlers = [
            parts.window.table.handlers[Event::LeftButtonDown as usize],
            parts.accept_button.action,
            parts.cancel_button.action,
        ];
        self.note(SystemCall::DoTask, WindowRef::NONE).numbers =
            handlers.map(choice_handler_number);
        let tasks_handled = self
            .calls
            .iter()
            .filter(|noted| noted.call as u8 == SystemCall::DoTask as u8)
            .count();
        if tasks_handled == self.answer as usize {
            let handled_before = set_event_window(game, CHOICE_DIALOG_PART);
            dialog.click_button(game, self.clicked_button);
            set_event_window(game, handled_before);
        }
        self.answer as i16
    }

    /// Matches the oracle's runner of ColChild_DragIcon: the tasks handled are scripted, and
    /// each calls the window's routine for the mouse only where that is the drag's own. Each
    /// is noted with whether the window has a routine for a left click.
    fn do_drag_task(&mut self, game: &mut Game, window: &mut ChildWindowParts) -> i16 {
        let handlers = window.window.table.handlers;
        let has_left_click = handlers[Event::LeftClick as usize] != Handler::NONE;
        self.note(SystemCall::DoTask, WindowRef::NONE).numbers[0] = i16::from(has_left_click);
        let tasks_handled = self
            .calls
            .iter()
            .filter(|noted| noted.call as u8 == SystemCall::DoTask as u8)
            .count();
        match tasks_handled {
            2 | 3 if handlers[Event::MouseMove as usize] == DRAG_ON_MOUSE_MOVE => {
                let (x, y) = drag_move_from_the_corner(window, tasks_handled - 2);
                handle_the_drag_event(game, window, |game, window| {
                    col_child_drag_icon_move(
                        game,
                        self,
                        &window.window.port,
                        &window.window.screen,
                        &window.frame,
                        x,
                        y,
                    );
                });
            }
            4 if handlers[Event::LeftButtonUp as usize] == DRAG_ON_MOUSE_UP => {
                let (x, y) = drag_move_from_the_corner(window, 2);
                handle_the_drag_event(game, window, |game, window| {
                    col_child_drag_icon_mup(
                        game,
                        self,
                        &window.window.port,
                        &window.window.screen,
                        &mut window.frame,
                        x,
                        y,
                    );
                });
            }
            _ => {}
        }
        if tasks_handled > MOST_DRAG_TASKS {
            window.frame.dropped = 1;
        }
        self.answer as i16
    }

    fn disable_parent(&mut self, window: WindowRef) {
        self.note(SystemCall::DisableParent, window);
    }

    fn enable_parent(&mut self, window: WindowRef) {
        self.note(SystemCall::EnableParent, window);
    }

    fn flush_input(&mut self) {
        self.note(SystemCall::FlushInput, WindowRef::NONE);
    }

    fn wait_ticks(&mut self, ticks: i16) {
        self.note(SystemCall::WaitTicks, WindowRef::NONE).numbers[0] = ticks;
    }

    fn show_window(&mut self, window: WindowRef) {
        self.note(SystemCall::ShowWindow, window);
    }

    fn hide_window(&mut self, window: WindowRef) {
        self.note(SystemCall::HideWindow, window);
    }

    fn set_focus(&mut self, window: WindowRef) {
        self.note(SystemCall::SetFocus, window);
    }

    fn center_window(&mut self, window: WindowRef, x_shift: i16, y_shift: i16) {
        self.note(SystemCall::CenterWindow, window).numbers = [x_shift, y_shift, 0];
    }

    fn enable_window(&mut self, window: WindowRef, takes_input: bool) {
        self.note(SystemCall::EnableWindow, window).numbers[0] = i16::from(takes_input);
    }

    fn set_background(&mut self, window: WindowRef, color: u8) {
        self.note(SystemCall::SetBackground, window).numbers[0] = i16::from(color);
    }

    fn set_window_title(&mut self, window: WindowRef, title: &[u8]) {
        self.note_text(SystemCall::SetWindowTitle, window, title);
    }

    fn validate_rect(&mut self, window: WindowRef, area: Option<&Rect>) {
        self.note(SystemCall::ValidateRect, window).area = area.copied();
    }

    fn dispose_window(&mut self, window: WindowRef) -> WindowRef {
        self.note(SystemCall::DisposeWindow, window);
        WindowRef(self.answer)
    }

    /// Matches the oracle's stand-in, which notes the place as the edges of an area.
    fn create_window(
        &mut self,
        kind: WindowKind,
        title: &[u8],
        style: i16,
        place: &ScreenBox,
        parent: WindowRef,
    ) -> WindowRef {
        let call = match kind {
            WindowKind::Drawn => SystemCall::CreateWindow,
            WindowKind::Film => SystemCall::CreateFilmWindow,
        };
        let noted = self.note_text(call, parent, title);
        noted.numbers[0] = style;
        noted.area = Some(Rect {
            left: place.x,
            top: place.y,
            right: place.width,
            bottom: place.height,
        });
        WindowRef(self.answer)
    }

    fn attach_object(&mut self, window: WindowRef, object: WindowRef) {
        self.note(SystemCall::AttachObject, window).long_number = object.0;
    }

    fn subclass_window(&mut self, window: WindowRef, object: WindowRef) {
        self.note(SystemCall::SubclassWindow, window).long_number = object.0;
    }

    fn subclass_dialog(&mut self, window: WindowRef, object: WindowRef) {
        self.note(SystemCall::SubclassDialog, window).long_number = object.0;
    }

    fn subclass_port(&mut self, window: WindowRef, object: WindowRef) {
        self.note(SystemCall::SubclassPort, window).long_number = object.0;
    }

    fn set_window_icon(&mut self, window: WindowRef, icon: i16) {
        self.note(SystemCall::SetWindowIcon, window).numbers[0] = icon;
    }

    fn set_drag_height(&mut self, window: WindowRef, drag_height: i16) {
        self.note(SystemCall::SetDragHeight, window).numbers[0] = drag_height;
    }

    fn is_window_minimized(&mut self, window: WindowRef) -> i16 {
        self.note(SystemCall::IsWindowMinimized, window);
        self.answer as i16
    }

    fn show_control(&mut self, control_window: i16) {
        self.note(SystemCall::ShowControl, WindowRef::NONE).numbers[0] = control_window;
    }

    fn hide_control(&mut self, control_window: i16) {
        self.note(SystemCall::HideControl, WindowRef::NONE).numbers[0] = control_window;
    }

    fn invalidate_control(&mut self, control_window: i16) {
        self.note(SystemCall::InvalidateControl, WindowRef::NONE)
            .numbers[0] = control_window;
    }

    fn sub_menu(&mut self, menu: i16, position: i16) -> u16 {
        self.note(SystemCall::SubMenu, WindowRef::NONE).numbers = [menu, position, 0];
        self.answer as u16
    }

    fn delete_menu_item(&mut self, menu: i16, position: i16, item: i16) {
        self.note(SystemCall::DeleteMenuItem, WindowRef::NONE)
            .numbers = [menu, position, item];
    }

    fn enable_menu_item(&mut self, menu: i16, item_id: u32, enable: i8) {
        let noted = self.note(SystemCall::EnableMenuItem, WindowRef::NONE);
        noted.numbers = [menu, i16::from(enable), 0];
        noted.long_number = item_id;
    }

    fn is_key_pressed(&mut self, kind: i16) -> i16 {
        self.note(SystemCall::IsKeyPressed, WindowRef::NONE).numbers[0] = kind;
        self.answer as i16
    }

    fn mouse_position(&mut self, window: WindowRef) -> (i16, i16) {
        self.note(SystemCall::MousePosition, window);
        match &mut self.mouse_looks {
            Some(looks) => looks
                .pop_front()
                .expect("the mouse is looked at only while the button is held"),
            None => self.pair,
        }
    }

    fn wait_mouse_button(&mut self, window: WindowRef, left: bool, remove: i8, wait: i8) -> i16 {
        self.note(SystemCall::WaitMouseButton, window).numbers =
            [i16::from(left), i16::from(remove), i16::from(wait)];
        match &self.mouse_looks {
            Some(looks) => i16::from(looks.is_empty()),
            None => self.answer as i16,
        }
    }

    fn scroll_range(&mut self, window: WindowRef, is_vertical: bool) -> (i16, i16) {
        self.note(SystemCall::ScrollRange, window).numbers[0] = i16::from(is_vertical);
        self.pair
    }

    fn text_length(&mut self, font: i16, text: &[u8]) -> i16 {
        self.note_text(SystemCall::TextLength, WindowRef::NONE, text)
            .numbers[0] = font;
        (self.answer as i16).wrapping_add(self.letter_width.wrapping_mul(text.len() as i16))
    }

    fn line_height(&mut self, font: i16) -> i16 {
        self.note(SystemCall::LineHeight, WindowRef::NONE).numbers[0] = font;
        self.answer as i16
    }

    /// Matches the oracle's stand-in: the font made is the low half of the answer.
    fn type_font(&mut self, kind: i16, height: i16) -> i16 {
        let noted = self.note(SystemCall::TypeFont, WindowRef::NONE);
        noted.numbers[0] = kind;
        noted.numbers[1] = height;
        self.answer as i16
    }

    /// Matches the oracle's stand-in: the height is the high half of the answer.
    fn text_height(&mut self, font: i16) -> i16 {
        self.note(SystemCall::TextHeight, WindowRef::NONE).numbers[0] = font;
        (self.answer >> 16) as i16
    }

    fn release_font(&mut self, font: i16) {
        self.note(SystemCall::ReleaseFont, WindowRef::NONE).numbers[0] = font;
    }

    fn destroy_cursor(&mut self, cursor: i16) {
        self.note(SystemCall::DestroyCursor, WindowRef::NONE)
            .numbers[0] = cursor;
    }

    fn destroy_menu(&mut self, menu: i16) {
        self.note(SystemCall::DestroyMenu, WindowRef::NONE).numbers[0] = menu;
    }

    fn close_control(&mut self, kind: i16, control_window: i16) {
        let noted = self.note(SystemCall::CloseControl, WindowRef::NONE);
        noted.numbers[0] = kind;
        noted.numbers[1] = control_window;
    }

    fn dispose_button(&mut self, control_window: i16) {
        self.note(SystemCall::DisposeButton, WindowRef::NONE)
            .numbers[0] = control_window;
    }

    fn dispose_check_box(&mut self, control_window: i16) {
        self.note(SystemCall::DisposeCheckBox, WindowRef::NONE)
            .numbers[0] = control_window;
    }

    fn dispose_region(&mut self, control_window: i16) {
        self.note(SystemCall::DisposeRegion, WindowRef::NONE)
            .numbers[0] = control_window;
    }

    fn release_scroll_bar(&mut self, control_window: i16) {
        self.note(SystemCall::ReleaseScrollBar, WindowRef::NONE)
            .numbers[0] = control_window;
    }

    fn release_edit_box(&mut self, control_window: i16) {
        self.note(SystemCall::ReleaseEditBox, WindowRef::NONE)
            .numbers[0] = control_window;
    }

    fn release_list_box(&mut self, control_window: i16) {
        self.note(SystemCall::ReleaseListBox, WindowRef::NONE)
            .numbers[0] = control_window;
    }

    fn release_image_button(&mut self, control_window: i16) {
        self.note(SystemCall::ReleaseImageButton, WindowRef::NONE)
            .numbers[0] = control_window;
    }

    fn desktop_size(&mut self) -> Rect {
        self.note(SystemCall::DesktopSize, WindowRef::NONE);
        self.desktop
    }

    fn is_left_button_down(&mut self) -> i16 {
        self.note(SystemCall::IsLeftButtonDown, WindowRef::NONE);
        self.answer as i16
    }

    fn is_right_button_down(&mut self) -> i16 {
        self.note(SystemCall::IsRightButtonDown, WindowRef::NONE);
        self.answer as i16
    }

    fn is_window_maximized(&mut self, window: WindowRef) -> i16 {
        self.note(SystemCall::IsWindowMaximized, window);
        self.maximized.unwrap_or(self.answer as i16)
    }

    fn maximize_window(&mut self, window: WindowRef) {
        self.note(SystemCall::MaximizeWindow, window);
    }

    fn restore_window(&mut self, window: WindowRef) {
        self.note(SystemCall::RestoreWindow, window);
    }

    fn fit_window(&mut self, window: WindowRef, area: Option<&Rect>) {
        self.note(SystemCall::FitWindow, window).area = area.copied();
    }

    fn parent_size(&mut self, window: WindowRef) -> Rect {
        self.note(SystemCall::ParentSize, window);
        self.desktop
    }

    fn window_size(&mut self, window: WindowRef) -> Rect {
        self.note(SystemCall::WindowSize, window);
        self.window_size.unwrap_or(self.desktop)
    }

    fn set_cursor(&mut self, window: WindowRef, cursor: i16, now: i16) {
        self.note(SystemCall::SetCursor, window).numbers = [cursor, now, 0];
    }

    fn set_cursor_by_id(&mut self, window: WindowRef, cursor_id: i16) {
        self.note(SystemCall::SetCursorById, window).numbers[0] = cursor_id;
    }

    fn set_menu_item_text(&mut self, menu: i16, item_id: i32, text: &[u8]) {
        let noted = self.note_text(SystemCall::SetMenuItemText, WindowRef::NONE, text);
        noted.numbers[0] = menu;
        noted.long_number = item_id as u32;
    }

    fn focus_at_or_after(&mut self, window: WindowRef, _controls: &Controls, control: FarPointer) {
        let control_number = match self.focus_object {
            Some(object) => control.0.wrapping_sub(object.0) as i16,
            None => chained_control_at(control),
        };
        self.note(SystemCall::FocusAtOrAfter, window).numbers[0] = control_number;
    }

    fn set_scroll_bar_range(&mut self, control_window: i16, least: i16, greatest: i16) {
        self.note(SystemCall::SetScrollBarRange, WindowRef::NONE)
            .numbers = [control_window, least, greatest];
    }

    fn set_scroll_bar_place(&mut self, control_window: i16, place: i16) {
        self.note(SystemCall::SetScrollBarPlace, WindowRef::NONE)
            .numbers = [control_window, place, 0];
    }

    fn move_control(&mut self, control_window: i16, x: i16, y: i16) {
        self.note(SystemCall::MoveControl, WindowRef::NONE).numbers = [control_window, x, y];
    }

    fn set_window_menu(&mut self, window: WindowRef, menu: i16) {
        self.note(SystemCall::SetWindowMenu, window).numbers[0] = menu;
    }

    fn hide_menu_bar(&mut self) {
        self.note(SystemCall::HideMenuBar, WindowRef::NONE);
    }

    fn show_menu_bar(&mut self) {
        self.note(SystemCall::ShowMenuBar, WindowRef::NONE);
    }

    fn set_client_size(&mut self, window: WindowRef, width: i16, height: i16) {
        self.note(SystemCall::SetClientSize, window).numbers = [width, height, 0];
    }

    fn set_window_cursor(&mut self, window: WindowRef, cursor: i16) {
        self.note(SystemCall::SetWindowCursor, window).numbers[0] = cursor;
    }

    fn keep_cursor(&mut self, window: WindowRef, cursor: i16, now: i16) {
        self.note(SystemCall::KeepCursor, window).numbers = [cursor, now, 0];
    }

    fn select_palette(&mut self, window: WindowRef, palette: u16) {
        self.note(SystemCall::SelectPalette, window).numbers[0] = palette as i16;
    }

    fn set_control_text(&mut self, control_window: i16, text: &[u8]) {
        self.note_text(SystemCall::SetControlText, WindowRef::NONE, text)
            .numbers[0] = control_window;
    }

    fn text_row_area(&mut self, text: &[u8], x: i16, y: i16) -> Rect {
        self.note_text(SystemCall::TextRowArea, WindowRef::NONE, text)
            .numbers = [x, y, 0];
        Rect {
            left: x,
            top: y,
            right: x + TEXT_ROW_LETTER_WIDTH * text.len() as i16,
            bottom: y + TEXT_ROW_HEIGHT,
        }
    }

    /// Matches the oracle's stand-in: every line is the text of every control.
    fn copy_list_line(&mut self, list_window: i16, line: i16, text: &mut [u8]) {
        self.note(SystemCall::CopyListLine, WindowRef::NONE).numbers = [list_window, line, 0];
        text[..TEXT_OF_EVERY_CONTROL.len()].copy_from_slice(TEXT_OF_EVERY_CONTROL);
    }

    /// Matches the oracle's stand-in: every line is the text of every control.
    fn copy_picked_list_line(&mut self, list_window: i16, text: &mut [u8]) {
        self.note(SystemCall::CopyPickedListLine, WindowRef::NONE)
            .numbers[0] = list_window;
        text[..TEXT_OF_EVERY_CONTROL.len()].copy_from_slice(TEXT_OF_EVERY_CONTROL);
    }

    fn add_list_line(&mut self, list_window: i16, text: &[u8]) {
        self.note_text(SystemCall::AddListLine, WindowRef::NONE, text)
            .numbers[0] = list_window;
    }

    fn copy_window_text(&mut self, control_window: i16, text: &mut [u8]) {
        self.note(SystemCall::CopyWindowText, WindowRef::NONE)
            .numbers[0] = control_window;
        text[..TEXT_OF_EVERY_CONTROL.len()].copy_from_slice(TEXT_OF_EVERY_CONTROL);
    }

    fn set_edit_limit(&mut self, control_window: i16, limit: i16) {
        self.note(SystemCall::SetEditLimit, WindowRef::NONE).numbers = [control_window, limit, 0];
    }

    fn client_height(&mut self, window: WindowRef) -> i16 {
        self.note(SystemCall::ClientHeight, window);
        self.answer as i16
    }

    fn client_width(&mut self, window: WindowRef) -> i16 {
        self.note(SystemCall::ClientWidth, window);
        self.answer as i16
    }

    fn minimize_window(&mut self, window: WindowRef) {
        self.note(SystemCall::MinimizeWindow, window);
    }

    fn move_window(&mut self, window: WindowRef, left: i16, top: i16) {
        self.note(SystemCall::MoveWindow, window).numbers = [left, top, 0];
    }

    fn capture_mouse(&mut self, window: WindowRef) {
        self.note(SystemCall::CaptureMouse, window);
    }

    fn release_mouse(&mut self) {
        self.note(SystemCall::ReleaseMouse, WindowRef::NONE);
    }

    fn draw_menu_bar(&mut self, window: WindowRef) {
        self.note(SystemCall::DrawMenuBar, window);
    }

    fn init_menu(&mut self, id: i16) -> i16 {
        self.note(SystemCall::InitMenu, WindowRef::NONE).numbers[0] = id;
        self.answer as i16
    }

    fn load_cursor(&mut self, id: i16) -> i16 {
        self.note(SystemCall::LoadCursor, WindowRef::NONE).numbers[0] = id;
        self.answer as i16
    }

    fn insert_menu_item(&mut self, menu: i16, position: i16, item: i16, text: &[u8], id: u16) {
        let noted = self.note_text(SystemCall::InsertMenuItem, WindowRef::NONE, text);
        noted.numbers = [menu, position, item];
        noted.long_number = u32::from(id);
    }

    fn insert_menu_item_with_next_id(&mut self, menu: i16, position: i16, item: i16, text: &[u8]) {
        self.note_text(SystemCall::InsertMenuItemNextId, WindowRef::NONE, text)
            .numbers = [menu, position, item];
    }

    fn append_menu_item(&mut self, menu: i16, text: &[u8], id: u16) {
        self.note_text(SystemCall::AppendMenuItem, WindowRef::NONE, text)
            .numbers = [menu, id as i16, 0];
    }

    fn append_sub_menu_item(&mut self, menu: i16, position: i16, text: &[u8], id: u16) {
        self.note_text(SystemCall::AppendSubMenuItem, WindowRef::NONE, text)
            .numbers = [menu, position, id as i16];
    }

    fn delete_menu_item_by_id(&mut self, menu: i16, id: u16) {
        self.note(SystemCall::DeleteMenuItemById, WindowRef::NONE)
            .numbers = [menu, id as i16, 0];
    }

    fn track_popup_menu(&mut self, menu: u16, window: WindowRef, x: i16, y: i16) {
        self.note(SystemCall::TrackPopupMenu, window).numbers = [menu as i16, x, y];
    }

    fn scroll_bar_range(&mut self, control_window: i16) -> (i16, i16) {
        self.note(SystemCall::ScrollBarRange, WindowRef::NONE)
            .numbers[0] = control_window;
        self.pair
    }
}

impl Drawing for NotingSystem {
    fn init_port(&mut self, port: &mut Port, area: Option<&Rect>) -> i16 {
        self.note(SystemCall::InitPort, port.window).area = area.copied();
        if self.made_ports_get_rows {
            port.rows = MADE_PORT_ROWS;
        }
        self.answer as i16
    }

    fn extract_sprite(
        &mut self,
        sprite: &mut Sprite,
        from: &Port,
        transparent: u8,
        x: i16,
        y: i16,
        width: i16,
        height: i16,
    ) {
        if self.marks_cut_pictures {
            let earlier_cuts = self
                .calls
                .iter()
                .filter(|noted| matches!(noted.call, SystemCall::ExtractSprite));
            sprite.bounds.left = earlier_cuts.count() as i16 + 1;
        }
        let noted = self.note(SystemCall::ExtractSprite, from.window);
        noted.numbers = [x, y, width];
        noted.long_number = u32::from(height as u16) | u32::from(transparent) << 16;
    }

    /// Matches the oracle's stand-in: the picture is as large as `pair` says, and its
    /// surface is `PICTURE_SURFACE`.
    fn load_picture(
        &mut self,
        port: &mut Port,
        picture: i16,
        first_color: i16,
        color_count: i16,
        colors: FarPointer,
    ) -> i16 {
        let noted = self.note(SystemCall::LoadPicture, WindowRef::NONE);
        noted.numbers = [picture, first_color, color_count];
        noted.long_number = if colors == SET_UP_COLORS {
            1
        } else {
            2 * u32::from(colors == GAME_PALETTE_AT)
        };
        (port.width, port.height) = self.pair;
        port.window = PICTURE_SURFACE;
        port.pixels = PICTURE_PIXELS;
        port.rows = PICTURE_ROWS;
        1
    }

    fn sync_port_colors(&mut self, port: &mut Port, colors: FarPointer) {
        self.note(SystemCall::SyncPortColors, port.window)
            .long_number = u32::from(colors == WINDOW_COLORS);
    }

    fn dispose_port(&mut self, port: &mut Port) {
        self.note(SystemCall::DisposePort, port.window);
    }

    fn lock_port(&mut self, port: &mut Port) {
        self.note(SystemCall::LockPort, port.window);
    }

    fn unlock_port(&mut self, port: &mut Port) {
        self.note(SystemCall::UnlockPort, port.window);
    }

    fn init_port_sized(&mut self, port: &mut Port, width: i16, height: i16) -> i16 {
        self.note(SystemCall::InitPortSized, port.window).numbers = [width, height, 0];
        if self.made_ports_get_rows {
            port.rows = SIZED_PORT_ROWS;
        }
        self.answer as i16
    }

    fn copy_to_screen(&mut self, port: &Port, screen: &Screen, source: &Rect, destination: &Rect) {
        self.note(SystemCall::CopyFromPort, port.window).area = Some(*source);
        self.note(SystemCall::CopyOntoScreen, screen.window).area = Some(*destination);
    }

    /// Matches the oracle's listener: noted as two calls, the surface copied from with the
    /// area copied, then the surface copied onto with the area it is copied to.
    fn copy_to_port(&mut self, from: &Port, onto: &Port, source: &Rect, destination: &Rect) {
        self.note(SystemCall::CopyFromPort, from.window).area = Some(*source);
        self.note(SystemCall::CopyOntoPort, onto.window).area = Some(*destination);
    }

    fn frame_info_rect(&mut self, port: &Port, area: &Rect, depth: i16, light: i16, dark: i16) {
        let noted = self.note(SystemCall::FrameInfoRect, port.window);
        noted.area = Some(*area);
        noted.numbers = [depth, light, dark];
    }

    fn draw_rect(&mut self, port: &Port, area: &Rect) {
        self.note(SystemCall::DrawRect, port.window).area = Some(*area);
    }

    fn draw_raised_rect(&mut self, port: &Port, area: &Rect) {
        self.note(SystemCall::DrawRaisedRect, port.window).area = Some(*area);
    }

    fn set_clip(&mut self, port: &Port, area: &Rect) {
        self.note(SystemCall::SetClip, port.window).area = Some(*area);
    }

    fn reset_clip(&mut self, port: &Port) {
        self.note(SystemCall::ResetClip, port.window);
    }

    /// Matches the oracle's stand-in: the colours are noted by a sum of their bytes.
    fn fill_game_palette(&mut self, first: i16, count: i16, colors: &[u8]) {
        let color_bytes = &colors[..count as usize * BYTES_OF_A_COLOR];
        self.note(SystemCall::FillGamePalette, WindowRef::NONE)
            .numbers = [first, count, sum_of_colors(color_bytes)];
    }

    fn set_game_palette_color(&mut self, index: i16, red: u8, green: u8, blue: u8) {
        let noted = self.note(SystemCall::SetGamePaletteColor, WindowRef::NONE);
        noted.numbers = [index, i16::from(red), i16::from(green)];
        noted.long_number = u32::from(blue);
    }

    fn copy_palette_colors(
        &mut self,
        colors: &ColorTable,
        first: i16,
        count: i16,
        into: &mut [u8],
    ) {
        self.note(SystemCall::CopyPaletteColors, WindowRef::NONE)
            .numbers = [first, count, colors.palette as i16];
        let color_bytes = &mut into[..count as usize * BYTES_OF_A_COLOR];
        for (place, byte) in color_bytes.iter_mut().enumerate() {
            *byte = copied_color_byte(colors.palette, first, place);
        }
    }

    fn open_curtain(
        &mut self,
        covering: WindowRef,
        uncovered: WindowRef,
        window: WindowRef,
        area: &Rect,
        (across, down): (i16, i16),
        step: i16,
    ) {
        let noted = self.note(SystemCall::OpenCurtain, window);
        noted.long_number = covering.0;
        noted.numbers = [across, down, step];
        noted.area = Some(*area);
        self.note(SystemCall::CurtainUncovers, uncovered);
    }

    fn set_sprite_scale(&mut self, numerator: i16, denominator: i16) {
        let noted = self.note(SystemCall::SetSpriteScale, WindowRef::NONE);
        noted.numbers[0] = numerator;
        noted.numbers[1] = denominator;
    }

    /// Matches the oracle's stand-in: the scale is the pair.
    fn sprite_scale(&mut self) -> (i16, i16) {
        self.note(SystemCall::GetSpriteScale, WindowRef::NONE);
        self.pair
    }

    fn fill_port(&mut self, port: &Port, color: i16) {
        self.note(SystemCall::FillPort, port.window).numbers[0] = color;
    }

    /// Matches the oracle's stand-in: pictures are told apart by the left of their
    /// bounds, and their pixels are left alone.
    fn copy_sprite_onto(&mut self, from: &Sprite, onto: &mut Sprite) {
        let noted = self.note(SystemCall::CopySpriteOnto, WindowRef::NONE);
        noted.numbers[0] = onto.bounds.left;
        noted.long_number = from.bounds.left as u32;
    }

    fn copy_sprite_onto_at(&mut self, from: &Sprite, onto: &mut Sprite, x: i16, y: i16) {
        let noted = self.note(SystemCall::CopySpriteOntoAt, WindowRef::NONE);
        noted.numbers = [onto.bounds.left, x, y];
        noted.long_number = from.bounds.left as u32;
    }

    /// Matches the oracle's stand-in: the picture is marked with its resource, as a picture
    /// is numbered by the left edge of its bounds, and has no memory of its own.
    fn init_sprite(&mut self, sprite: &mut Sprite, resource: i16) {
        *sprite = Sprite::EMPTY;
        sprite.bounds.left = resource;
        if let Some(width_of) = self.picture_widths {
            sprite.area.right = width_of(resource);
        }
        if let Some(height_of) = self.picture_heights {
            let width_of = self
                .picture_widths
                .expect("a runner that gives pictures a height gives them a width");
            sprite.area.bottom = height_of(resource);
            sprite.bounds.right = resource.wrapping_add(width_of(resource));
            sprite.bounds.bottom = height_of(resource);
        }
        self.note(SystemCall::InitSprite, WindowRef::NONE).numbers[0] = resource;
    }

    fn load_game_palette(&mut self, resource: i16) {
        let is_the_game_palette = 1;
        self.note(SystemCall::LoadGamePalette, WindowRef::NONE)
            .numbers[..2]
            .copy_from_slice(&[resource, is_the_game_palette]);
    }

    fn init_sprite_sized(&mut self, sprite: &mut Sprite, width: i16, height: i16, color: u8) {
        let noted = self.note(SystemCall::InitSpriteSized, WindowRef::NONE);
        noted.numbers = [width, height, i16::from(color)];
        noted.long_number = sprite.bounds.left as u32;
    }

    /// Matches the oracle, where the original's own destructor finds no memory to let go
    /// of: the stand-in for making a picture gives it none.
    fn dispose_sprite(&mut self, _: &mut Sprite) {}

    fn change_sprite_color(&mut self, sprite: &mut Sprite, from: u8, to: u8) {
        let noted = self.note(SystemCall::ChangeSpriteColor, WindowRef::NONE);
        noted.numbers = [i16::from(from), i16::from(to), 0];
        noted.long_number = sprite.bounds.left as u32;
    }

    fn set_hot_spot(&mut self, sprite: &mut Sprite, x: i16, y: i16) {
        let noted = self.note(SystemCall::SetHotSpot, WindowRef::NONE);
        noted.numbers = [x, y, 0];
        noted.long_number = sprite.bounds.left as u32;
    }

    /// Matches the oracle's stand-in: the clip is the desktop.
    fn clip(&mut self, port: &Port) -> Rect {
        self.note(SystemCall::GetClip, port.window);
        self.desktop
    }

    fn make_palette(&mut self) -> u16 {
        self.note(SystemCall::MakePalette, WindowRef::NONE);
        MADE_PALETTE
    }

    /// Matches the oracle's stand-in for the blitter.
    fn wipe_rows_pass(&mut self, pass: &WipePass) {
        let noted = self.note(SystemCall::WipeRowsPass, WindowRef(pass.onto_pixels.0));
        noted.numbers = [pass.first_row, pass.rows_at_a_time, pass.transparent_color];
        noted.area = Some(Rect {
            left: pass.source_left,
            top: pass.source_top,
            right: pass.x,
            bottom: pass.y,
        });
        let numbers = [
            pass.from_pixels.0,
            pass.from_rows.0,
            pass.onto_rows.0,
            i32::from(pass.width) as u32,
            i32::from(pass.height) as u32,
        ];
        let order = pass.order.iter().map(|&entry| i32::from(entry) as u32);
        noted.long_number = numbers.into_iter().chain(order).fold(0, |sum: u32, value| {
            sum.wrapping_mul(31).wrapping_add(value)
        });
    }

    fn hot_spot(&mut self, sprite: &Sprite) -> (i16, i16) {
        self.note(SystemCall::GetHotSpot, WindowRef::NONE)
            .long_number = sprite.bounds.left as u32;
        (sprite.area.right, sprite.area.bottom)
    }

    fn delete_palette(&mut self, palette: u16) {
        self.note(SystemCall::DeletePalette, WindowRef::NONE)
            .numbers[0] = palette as i16;
    }

    fn set_text_color(&mut self, color: u8) {
        self.note(SystemCall::SetTextColor, WindowRef::NONE).numbers[0] = i16::from(color);
    }

    /// Matches the oracle's stand-in: noted with the font's handle is
    /// a sum over all the text's bytes, each times its place counted from one.
    fn draw_text(&mut self, port: &Port, font: &Font, text: &[u8], x: i16, y: i16, alignment: i16) {
        let sum = text.iter().zip(1u16..).fold(0u16, |sum, (byte, place)| {
            sum.wrapping_add(u16::from(*byte).wrapping_mul(place))
        });
        let noted = self.note_text(SystemCall::DrawText, port.window, text);
        noted.numbers = [x, y, alignment];
        noted.long_number = u32::from(sum) << 16 | u32::from(font.handle as u16);
    }

    fn fill_area(&mut self, port: &Port, area: &Rect, color: i16) {
        let noted = self.note(SystemCall::FillArea, port.window);
        noted.numbers[0] = color;
        noted.area = Some(*area);
    }

    fn draw_line(&mut self, port: &Port, ends: &Rect) {
        self.note(SystemCall::DrawLine, port.window).area = Some(*ends);
    }

    fn set_pixel(&mut self, port: &Port, x: i16, y: i16, color: i16) {
        self.note(SystemCall::SetPixel, port.window).numbers = [x, y, color];
    }

    /// Matches the oracle's stand-in: a colour made from the port's surface and the place.
    fn color_at(&mut self, port: &Port, x: i16, y: i16) -> u8 {
        let across = u32::from(x as u16).wrapping_mul(251);
        let down = u32::from(y as u16).wrapping_mul(241);
        port.window.0.wrapping_add(across).wrapping_add(down) as u8
    }

    fn draw_sprite(&mut self, sprite: &Sprite, port: &Port, x: i16, y: i16) -> Rect {
        self.note_picture(SystemCall::DrawSprite, sprite, port, [x, y, 0])
    }

    fn draw_sprite_shape(
        &mut self,
        sprite: &Sprite,
        port: &Port,
        x: i16,
        y: i16,
        mode: u8,
    ) -> Rect {
        self.note_picture(
            SystemCall::DrawSpriteShape,
            sprite,
            port,
            [x, y, i16::from(mode)],
        )
    }
}

/// Matches `oracle/groups/window_system.c`: the text every control has, with the zero
/// byte that ends it.
const TEXT_OF_EVERY_CONTROL: &[u8] = b"Typed in\0";
/// Where the original keeps the scroll bar that is set up; any address does.
const BAR_ADDRESS: FarPointer = FarPointer(0x1060_3000);

/// Matches `oracle/groups/window_system.c`.
const TEXT_ROW_LETTER_WIDTH: i16 = 8;
const TEXT_ROW_HEIGHT: i16 = 13;

impl NotingSystem {
    fn note_titled_control_made(
        &mut self,
        call: SystemCall,
        area: &Rect,
        made_for: FarPointer,
        title: &[u8],
        shown: i16,
    ) {
        let first_letters = &title[..title.len().min(TITLE_BYTES - 1)];
        let noted = self.note_control_made(call, area, made_for, shown);
        noted.title[..first_letters.len()].copy_from_slice(first_letters);
    }

    fn note_control_made(
        &mut self,
        call: SystemCall,
        area: &Rect,
        made_for: FarPointer,
        shown: i16,
    ) -> &mut NotedCall {
        let noted = self.note(call, WindowRef::NONE);
        noted.area = Some(*area);
        noted.numbers = [shown, i16::from(made_for == BAR_ADDRESS), 0];
        noted
    }
}

impl SystemControls for NotingSystem {
    fn init_button(&mut self, area: &Rect, button: FarPointer, title: &[u8], shown: i16) -> u16 {
        self.note_titled_control_made(SystemCall::InitButton, area, button, title, shown);
        self.answer as u16
    }

    /// Matches the oracle's stand-in: the corner and the colours are noted as an area.
    fn init_image_button(&mut self, button: FarPointer, look: &ImageButtonLook, shown: i16) -> u16 {
        let noted = self.note(SystemCall::InitImageButton, WindowRef::NONE);
        noted.area = Some(Rect {
            left: look.x,
            top: look.y,
            right: look.first_color,
            bottom: look.color_count,
        });
        noted.numbers = [look.pressed_picture, look.released_picture, shown];
        noted.long_number = u32::from(button == BAR_ADDRESS);
        self.answer as u16
    }

    /// Matches the oracle's stand-in: it writes back one more than the count given.
    fn build_radio_buttons(
        &mut self,
        count: &mut i16,
        area: &Rect,
        columns: i16,
        radio_set: FarPointer,
        names: &[&[u8]],
        shown: i16,
    ) -> i16 {
        let first_name: &[u8] = if *count > 0 { names[0] } else { b"" };
        let noted = self.note_text(SystemCall::BuildRadioButtons, WindowRef::NONE, first_name);
        noted.area = Some(*area);
        noted.numbers = [columns, *count, shown];
        noted.long_number = u32::from(radio_set == BAR_ADDRESS);
        *count = count.wrapping_add(1);
        (self.answer % MEMORY_HANDLE_COUNT) as i16
    }

    /// Matches the oracle's shared stand-in, set up as the radio set's runner sets it:
    /// counted, and nowhere for no handle.
    fn lock_memory(&mut self, handle: i16) -> FarPointer {
        self.memory_locks += 1;
        if handle == 0 {
            return FarPointer::NONE;
        }
        FarPointer(LOCKED_MEMORY_BASE | u32::from(handle as u16))
    }

    /// Matches the heap group's stand-in: counted.
    fn unlock_memory(&mut self, _: i16) {
        self.memory_unlocks += 1;
    }

    /// Matches the oracle's set of buttons: the window of each is the set's mark times
    /// `RADIO_MARK_STEP`, plus its place.
    fn radio_button_window(&mut self, buttons: FarPointer, place: i16) -> i16 {
        let mark = buttons.0.wrapping_sub(RADIO_BUTTONS_ADDRESS) as i16;
        mark.wrapping_mul(RADIO_MARK_STEP).wrapping_add(place)
    }

    /// Matches the oracle's set of buttons: the key of each is one of `RADIO_HOTKEYS`, picked
    /// by the two bits of the set's mark from twice its place.
    fn radio_button_hotkey(&mut self, buttons: FarPointer, place: i16) -> Hotkey {
        let mark = buttons.0.wrapping_sub(RADIO_BUTTONS_ADDRESS);
        RADIO_HOTKEYS[(mark >> (2 * place)) as usize % RADIO_HOTKEYS.len()]
    }

    fn push_button(&mut self, button_window: i16) {
        self.note(SystemCall::PushButton, WindowRef::NONE).numbers[0] = button_window;
    }

    fn click_check_box(&mut self, check_box_window: i16) {
        self.note(SystemCall::ClickCheckBox, WindowRef::NONE)
            .numbers[0] = check_box_window;
    }

    fn click_radio_button(&mut self, button_window: i16) {
        self.note(SystemCall::ClickRadioButton, WindowRef::NONE)
            .numbers[0] = button_window;
    }

    /// Matches the oracle's stand-in: the handle, the count, and how often memory was let
    /// go of before.
    fn dispose_radio_buttons(&mut self, count: i16, handle: i16) {
        let memory_unlocks = self.memory_unlocks;
        self.note(SystemCall::DisposeRadioButtons, WindowRef::NONE)
            .numbers = [handle, count, i16::from(memory_unlocks)];
    }

    fn init_region(&mut self, area: &Rect, region: FarPointer) -> u16 {
        self.note_control_made(SystemCall::InitRegion, area, region, 0);
        self.answer as u16
    }

    fn init_check_box(
        &mut self,
        area: &Rect,
        check_box: FarPointer,
        text: &[u8],
        shown: i16,
    ) -> u16 {
        self.note_titled_control_made(SystemCall::InitCheckBox, area, check_box, text, shown);
        self.answer as u16
    }

    fn init_edit_box(&mut self, area: &Rect, edit_box: FarPointer, style: u32, shown: i16) -> u16 {
        self.note_control_made(SystemCall::InitEditBox, area, edit_box, shown)
            .long_number = style;
        self.answer as u16
    }

    fn init_list_box(&mut self, area: &Rect, list_box: FarPointer, shown: i16) -> u16 {
        self.note_control_made(SystemCall::InitListBox, area, list_box, shown);
        self.answer as u16
    }

    fn init_scroll_bar(&mut self, area: &Rect, bar: FarPointer, style: u32, shown: i16) -> u16 {
        let noted = self.note(SystemCall::InitScrollBar, WindowRef::NONE);
        noted.area = Some(*area);
        noted.long_number = style;
        noted.numbers = [shown, i16::from(bar == BAR_ADDRESS), 0];
        self.answer as u16
    }
}

impl CdPlayer for NotingSystem {
    fn cd_time(&mut self) -> Option<(i16, i16)> {
        self.music_time
    }

    fn cd_track_count(&mut self) -> i16 {
        self.disc.player_calls += 1;
        self.disc.track_count
    }

    /// Answers as the music group's stand-in does.
    fn play_cd_track(&mut self, track: u8) -> i32 {
        self.disc.player_calls += 1;
        self.note(SystemCall::PlayCdTrack, WindowRef::NONE).numbers[0] = i16::from(track);
        TRACK_PLAYED_ANSWER
    }

    fn close_cd(&mut self) {
        self.disc.player_calls += 1;
        self.cd_closings += 1;
    }

    fn call_load_tray_when_a_track_ends(&mut self) {
        panic!("no routine compared here asks to be told when a track ends")
    }

    fn pause_cd(&mut self) {
        self.note(SystemCall::PauseCd, WindowRef::NONE);
    }

    fn unpause_cd(&mut self) {
        self.note(SystemCall::UnpauseCd, WindowRef::NONE);
    }

    fn open_cd_tray(&mut self) {
        self.note(SystemCall::OpenCdTray, WindowRef::NONE);
    }

    fn close_cd_tray(&mut self) {
        self.note(SystemCall::CloseCdTray, WindowRef::NONE);
    }
}

impl SoundPlayer for NotingSystem {
    fn play_sound(&mut self, _: &str) {
        self.disc.player_calls += 1;
    }
}

impl Handlers for NotingSystem {
    fn call(&mut self, handler: Handler) {
        self.note(SystemCall::HandlerCalled, WindowRef::NONE)
            .numbers[0] = handler.0 as i16;
    }

    fn call_with_number(&mut self, handler: Handler, number: i16) {
        self.note(SystemCall::HandlerCalled, WindowRef::NONE)
            .numbers = [handler.0 as i16, number, 0];
    }
}

impl TickClock for NotingSystem {
    fn ticks(&mut self) -> i32 {
        self.answer as i32
    }
}

/// What the routines work on.
struct Objects {
    screen: Screen,
    /// The drawing port of the game window whose window object `screen` is.
    port: Port,
    control: Control,
    button: Button,
    menu: Menu,
    font: Font,
    list: ListWindow,
}

/// Matches `oracle/groups/window_system.c`: where a test's menu object is.
const MENU_OBJECT_MARK: u32 = 0x4d4e_5500;

/// What a routine may be given besides the object it works on.
struct Given {
    numbers: [i16; 3],
    long_number: u32,
    title: &'static [u8],
    area: Option<Rect>,
}

/// What a routine gives: a number, or two numbers through pointers; nought for what it
/// does not give.
struct Outcome {
    result: i32,
    pair: (i16, i16),
}

fn nothing() -> Outcome {
    number(0)
}

fn number(result: impl Into<i32>) -> Outcome {
    Outcome {
        result: result.into(),
        pair: (0, 0),
    }
}

fn pair(pair: (i16, i16)) -> Outcome {
    Outcome { result: 0, pair }
}

/// An area travels as the oracle sends it: right and bottom in the high and low halves
/// of the result, left and top as the pair.
fn area(area: Rect) -> Outcome {
    Outcome {
        result: (i32::from(area.right) << 16) | i32::from(area.bottom as u16),
        pair: (area.left, area.top),
    }
}

type Thunk = fn(&mut NotingSystem, &mut Objects, &Given) -> Outcome;

/// Where the button that makes a child window small is, and its kind.
const MINIMIZE_BUTTON_ADDRESS: u32 = 0x1060_4000;
const MINIMIZE_BUTTON_KIND: i16 = 6;

/// Lets go of the game window whose drawing port and window object the objects hold.
fn end_game_window(
    system: &mut NotingSystem,
    objects: &mut Objects,
    end: fn(&mut NotingSystem, &mut GameWindowParts),
) -> Outcome {
    let mut window = game_window_of(objects);
    end(system, &mut window);
    keep_game_window(objects, &window);
    nothing()
}

/// A child window to let go of, whose game window the objects hold, and whose button that
/// makes it small has the first number given as its handle, is in the window when the
/// second number given is not nought, and has the third number given as its id.
fn child_window_to_end(objects: &Objects, given: &Given) -> (ChildWindowParts, Controls) {
    let button_address = FarPointer(MINIMIZE_BUTTON_ADDRESS);
    let mut window = ChildWindowParts {
        window: game_window_of(objects),
        frame: ChildWindow::default(),
        message: OwnMessage::BLANK,
        minimize_button: image_button_to_end(),
    };
    window.window.dialog.first_control = button_address;
    let is_in_window = given.numbers[1] != 0;
    let mut controls = Controls::default();
    controls.keep_at(
        button_address,
        Control {
            kind: MINIMIZE_BUTTON_KIND,
            id: given.numbers[2],
            window: if is_in_window {
                WindowRef(WINDOW_OBJECT_ADDRESS)
            } else {
                WindowRef::NONE
            },
            system_window: given.numbers[0],
            ..Control::default()
        },
    );
    (window, controls)
}

/// Lets go of the child window [`child_window_to_end`] makes, answering whether its button
/// that makes it small is still its first control.
fn end_child_window(
    system: &mut NotingSystem,
    objects: &mut Objects,
    given: &Given,
    end: impl FnOnce(&mut NotingSystem, &mut Controls, &mut ChildWindowParts, FarPointer),
) -> Outcome {
    let button_address = FarPointer(MINIMIZE_BUTTON_ADDRESS);
    let (mut window, mut controls) = child_window_to_end(objects, given);
    end(system, &mut controls, &mut window, button_address);
    keep_game_window(objects, &window.window);
    number(i16::from(
        window.window.dialog.first_control == button_address,
    ))
}

/// Where the Europe window's controls are, in the order the object holds them.
const EUROPE_WINDOW_CONTROLS: EuropeWindowControls<FarPointer> = EuropeWindowControls {
    minimize: FarPointer(MINIMIZE_BUTTON_ADDRESS),
    region: FarPointer(0x1060_4100),
    recruit: FarPointer(0x1060_4200),
    train: FarPointer(0x1060_4300),
    purchase: FarPointer(0x1060_4400),
    image: FarPointer(0x1060_4500),
};
/// Matches `oracle/groups/window_system.c`: the surface of the Europe window's picture.
const EUROPE_PICTURE_SURFACE: u32 = 0x0b0b_0005;

/// A child window to let go of, as [`child_window_to_end`] makes it, whose other controls
/// follow the button that makes it small in the window's list in the order given, each
/// with the id after the one before and, after that button, the objects' handle and the
/// ones after it.
fn child_window_with_controls_to_end(
    objects: &Objects,
    given: &Given,
    order: &[FarPointer],
) -> (ChildWindowParts, Controls) {
    let (child, mut controls) = child_window_to_end(objects, given);
    let minimize = *controls
        .get(order[0])
        .expect("the button that makes it small");
    let followers = (1i16..).take(order.len() - 1).map(|number| Control {
        id: given.numbers[2].wrapping_add(number),
        window: minimize.window,
        system_window: objects.button.system_window.wrapping_add(number - 1),
        ..Control::default()
    });
    let mut chain: Vec<Control> = std::iter::once(minimize).chain(followers).collect();
    for (control, next) in chain.iter_mut().zip(&order[1..]) {
        control.next = *next;
    }
    for (address, control) in order.iter().zip(chain) {
        controls.keep_at(*address, control);
    }
    (child, controls)
}

/// Which of the controls, counted from one, is first: nought for none, one past the last
/// for another.
fn first_control_among(first_control: FarPointer, order: &[FarPointer]) -> Outcome {
    let others = order.len() as i16 + 1;
    number(
        match order.iter().position(|address| *address == first_control) {
            Some(index) => index as i16 + 1,
            None if first_control == FarPointer::NONE => 0,
            None => others,
        },
    )
}

fn picture_on(surface: u32) -> Port {
    Port {
        window: WindowRef(surface),
        ..Port::default()
    }
}

fn end_europe_window(system: &mut NotingSystem, objects: &mut Objects, given: &Given) -> Outcome {
    let addresses = EUROPE_WINDOW_CONTROLS;
    let order = [
        addresses.minimize,
        addresses.region,
        addresses.recruit,
        addresses.train,
        addresses.purchase,
        addresses.image,
    ];
    let (child, mut controls) = child_window_with_controls_to_end(objects, given, &order);
    let mut window = EuropeWindowParts {
        child,
        recruit_button: Button::default(),
        train_button: Button::default(),
        purchase_button: Button::default(),
        image_button: image_button_to_end(),
        picture: picture_on(EUROPE_PICTURE_SURFACE),
    };
    europe_win_dtor(system, &mut controls, &mut window, &addresses);
    keep_game_window(objects, &window.child.window);
    first_control_among(window.child.window.dialog.first_control, &order)
}

/// Where a report window's controls are: the button that makes it small, the close button,
/// and the buttons a report makes with `new`.
const REPORT_MINIMIZE_BUTTON: FarPointer = FarPointer(MINIMIZE_BUTTON_ADDRESS);
const REPORT_CLOSE_BUTTON: FarPointer = FarPointer(0x1060_4100);
const REPORT_MADE_BUTTONS: ReportButtons = ReportButtons {
    previous: FarPointer(0x1060_4200),
    next: FarPointer(0x1060_4300),
    extra: FarPointer(0x1060_4400),
};

/// A report window to let go of, whose made buttons are those whose bit, counted from the
/// lowest for the first, is set in the objects' handle, with the order of its controls.
fn report_window_to_end(
    objects: &Objects,
    given: &Given,
) -> (ReportWindowParts, Controls, Vec<FarPointer>) {
    let handle = objects.button.system_window;
    let made_or_none = |place: u32, address: FarPointer| {
        if handle & (1 << place) != 0 {
            address
        } else {
            FarPointer::NONE
        }
    };
    let made_buttons = ReportButtons {
        previous: made_or_none(0, REPORT_MADE_BUTTONS.previous),
        next: made_or_none(1, REPORT_MADE_BUTTONS.next),
        extra: made_or_none(2, REPORT_MADE_BUTTONS.extra),
    };
    let order: Vec<FarPointer> = [REPORT_MINIMIZE_BUTTON, REPORT_CLOSE_BUTTON]
        .into_iter()
        .chain(made_buttons.in_order())
        .filter(|address| *address != FarPointer::NONE)
        .collect();
    let (child, controls) = child_window_with_controls_to_end(objects, given, &order);
    let window = ReportWindowParts {
        child,
        close_button: image_button_to_end(),
        report: ReportWindow {
            made_buttons,
            ..ReportWindow::default()
        },
    };
    (window, controls, order)
}

fn end_report_window(system: &mut NotingSystem, objects: &mut Objects, given: &Given) -> Outcome {
    let (mut window, mut controls, order) = report_window_to_end(objects, given);
    report_win_dtor(
        system,
        &mut controls,
        &mut window,
        REPORT_MINIMIZE_BUTTON,
        REPORT_CLOSE_BUTTON,
    );
    keep_game_window(objects, &window.child.window);
    first_control_among(window.child.window.dialog.first_control, &order)
}

/// Matches `oracle/groups/window_system.c`: the report a closed report window showed, and
/// the mark of the window whose modal loop runs.
const REPORT_SHOWN: i16 = 4;
const MODAL_WINDOW_MARK: u32 = 0x1060_7700;

/// Where a test's report window is, for the window whose event is handled.
const REPORT_WINDOW_OBJECT: WindowRef = WindowRef(0x1060_7a00);

type ReportCloser = fn(&mut Game, &mut NotingSystem, &mut Controls, &mut ReportWindowParts) -> i16;

/// A report window as [`report_window_to_end`] makes it, showing a report, whose modal loop
/// runs, and which runs as a modal window when the long number's low byte is not nought,
/// closed with `close`, which gives what the routine gives or nought. The report is the
/// window whose event is handled when the objects have a window, or when the routine needs
/// one.
fn close_report_with(
    system: &mut NotingSystem,
    objects: &mut Objects,
    given: &Given,
    needs_event_window: bool,
    close: ReportCloser,
) -> Outcome {
    let (mut window, mut controls, order) = report_window_to_end(objects, given);
    window.report.is_modal = given.long_number as u8;
    window.report.kind = REPORT_SHOWN;
    window.child.window.events.running = 1;
    let mut game = Game::blank();
    game.modal_window = WindowRef(MODAL_WINDOW_MARK);
    if needs_event_window || objects.screen.window != WindowRef::NONE {
        game.event_window = REPORT_WINDOW_OBJECT;
    }
    let given_back = close(&mut game, system, &mut controls, &mut window);
    keep_game_window(objects, &window.child.window);
    let still_running = u32::from(window.child.window.events.running != 0);
    let still_made: u32 = (window.report.made_buttons.in_order().iter())
        .enumerate()
        .filter(|(_, button)| **button != FarPointer::NONE)
        .map(|(place, _)| 2 << place)
        .sum();
    let first = first_control_among(window.child.window.dialog.first_control, &order).result;
    let marks = game.modal_window.0 + still_running + ((given_back as u32) << 4) + still_made;
    Outcome {
        result: marks as i32,
        pair: (first as i16, window.report.kind),
    }
}

/// A screen's label as the oracle makes it: a copy of the objects' game window when the
/// first number given is not nought, and none otherwise.
fn label_made_as_given(objects: &Objects, given: &Given) -> Option<GameWindowParts> {
    (given.numbers[0] != 0).then(|| game_window_of(objects))
}

/// What is named last in the high word, over whether a label is still there.
fn label_answer(named_last: i16, label: &Option<GameWindowParts>) -> i32 {
    ((u32::from(named_last as u16) << 16) | u32::from(label.is_some())) as i32
}

fn remove_colony_label(system: &mut NotingSystem, objects: &mut Objects, given: &Given) -> Outcome {
    let mut game = Game::blank();
    game.colony_label = label_made_as_given(objects, given);
    game.labelled_building = given.numbers[1];
    game.labelled_goods = given.numbers[2];
    game.labelled_cell = given.long_number as i16;
    label_remove_label(&mut game, system);
    Outcome {
        result: label_answer(game.labelled_cell, &game.colony_label),
        pair: (game.labelled_building, game.labelled_goods),
    }
}

fn remove_europe_label(system: &mut NotingSystem, objects: &mut Objects, given: &Given) -> Outcome {
    let mut game = Game::blank();
    game.europe_label = label_made_as_given(objects, given);
    game.europe_labelled = given.numbers[1];
    europe_remove_label(&mut game, system);
    Outcome {
        result: label_answer(0, &game.europe_label),
        pair: (game.europe_labelled, 0),
    }
}

/// Matches `oracle/groups/window_system.c`: the window popups open over before the
/// backdrop is closed.
const POPUP_PARENT_MARK: u32 = 0x1060_7800;

/// Where a test's backdrop is, which the oracle's allocator chooses for its own.
const BACKDROP_OBJECT: WindowRef = WindowRef(0x1060_7900);

/// The backdrop is a copy of the objects' window object when the first number given is not
/// nought, and there is none otherwise.
fn close_desktop_backdrop(
    system: &mut NotingSystem,
    objects: &mut Objects,
    given: &Given,
) -> Outcome {
    let mut game = Game::blank();
    if given.numbers[0] != 0 {
        game.backdrop_window = BACKDROP_OBJECT;
        game.backdrop = Some(EventWindowParts {
            screen: objects.screen,
            table: EventTable::EMPTY,
            events: EventWindow::NOT_RUNNING,
        });
    }
    game.popup_parent = WindowRef(POPUP_PARENT_MARK);
    close_backdrop(&mut game, system);
    let is_backdrop_kept = game.backdrop_window != WindowRef::NONE;
    let is_over_main_window = game.popup_parent == MAIN_WINDOW_OBJECT;
    number(i16::from(is_backdrop_kept) + 2 * i16::from(is_over_main_window))
}

/// Matches `oracle/groups/window_system.c`: the backdrop already open.
const OPEN_BACKDROP_MARK: WindowRef = WindowRef(0x1060_7a00);

/// A backdrop is already open when the first number given is not nought; the game's colours
/// are under the handle given, which the menu object holds.
fn open_desktop_backdrop(
    system: &mut NotingSystem,
    objects: &mut Objects,
    given: &Given,
) -> Outcome {
    let mut game = Game::blank();
    if given.numbers[0] != 0 {
        game.backdrop_window = OPEN_BACKDROP_MARK;
    }
    game.popup_parent = WindowRef(POPUP_PARENT_MARK);
    game.game_palette = colors_of_palette(objects.menu.handle as u16);
    open_backdrop(&mut game, system);
    let is_over_backdrop = game.popup_parent == game.backdrop_window;
    if game.backdrop_window == OPEN_BACKDROP_MARK {
        return number(2 * i16::from(is_over_backdrop));
    }
    let backdrop = game.backdrop.expect("a backdrop is opened");
    let draws_with_game_colors = backdrop.screen.color_table == GAME_PALETTE_AT;
    number(
        i16::from(game.backdrop_window != WindowRef::NONE)
            + 2 * i16::from(is_over_backdrop)
            + 4 * i16::from(draws_with_game_colors),
    )
}

/// What `oracle/groups/window_system.c` gives of a part of a window that shows a picture
/// over the desktop.
fn extend_with_super_part(bytes: &mut Vec<u8>, screen: &Screen, table: &EventTable) {
    bytes.extend(screen.window.0.to_le_bytes());
    bytes.extend(screen.style.to_le_bytes());
    bytes.push(u8::from(screen.color_table == GAME_PALETTE_AT));
    let mut others = *table;
    let left_click = set_on_lclick_1050_8f80(&mut others, Handler::NONE);
    let right_click = set_on_rclick_1050_8fb9(&mut others, Handler::NONE);
    let key = set_on_keydown_after_1050_8544(&mut others, Handler::NONE);
    bytes.push(u8::from(left_click == SUPER_WIN_LEFT_MOUSE_DOWN));
    bytes.push(u8::from(right_click == SUPER_WIN_RIGHT_MOUSE_DOWN));
    bytes.push(u8::from(key == SUPER_WIN_KEY_DOWN));
    let other_bytes = others
        .handlers
        .iter()
        .filter(|handler| **handler != Handler::NONE)
        .count()
        * size_of::<Handler>();
    bytes.extend((other_bytes as i16).to_le_bytes());
}

/// Each window made, among them none, desktops of each size, palettes with handles at the
/// ends of 16 bits and between, and the game's modal wait done and not.
#[test]
fn super_win_init_matches_the_original() {
    const UNTOUCHED_BYTE: u8 = 0x5a;
    const PALETTES: [u16; 3] = [0, 0x0b21, 0xffff];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut variant = 0;
    for window_made in ANSWERS {
        for desktop in DESKTOPS {
            for is_modal_done in [false, true] {
                variant += 1;
                let palette = cycled(&PALETTES, variant);
                oracle_input.extend(window_made.to_le_bytes());
                extend_with_edges(&mut oracle_input, desktop);
                oracle_input.extend(palette.to_le_bytes());
                oracle_input.push(u8::from(is_modal_done));

                let mut system = noting_system(window_made);
                system.desktop = desktop;
                let mut game = Game::blank();
                game.game_palette = colors_of_palette(palette);
                game.is_modal_done = is_modal_done;
                let parts = DialogWindowParts::all_bytes(UNTOUCHED_BYTE);
                let mut window = SuperWindowParts {
                    window: game_window_of_all_bytes(UNTOUCHED_BYTE),
                    backdrop_screen: parts.screen,
                    backdrop_table: parts.table,
                    backdrop_events: parts.events,
                    saved_colors: [UNTOUCHED_BYTE; GAME_COLOR_BYTES],
                };
                window.window.port.window = GAME_WINDOW_SURFACE;
                super_win_init(&mut game, &mut system, &mut window, INITIALISED_SCREEN_AT);
                ported_results.push(u8::from(game.is_modal_done));
                ported_results.extend(window.saved_colors);
                extend_with_super_part(
                    &mut ported_results,
                    &window.window.screen,
                    &window.window.table,
                );
                extend_with_super_part(
                    &mut ported_results,
                    &window.backdrop_screen,
                    &window.backdrop_table,
                );
                extend_with_calls(&mut ported_results, &system);
            }
        }
    }
    assert_matches_original("SuperWin_Init", &oracle_input, &ported_results);
}

/// Matches `oracle/groups/window_system.c`: the handle of the game's own colours.
const CHILD_GAME_PALETTE: u16 = 0x0b21;

/// Where the encyclopedia's close button is.
const PEDIA_CLOSE_BUTTON_ADDRESS: u32 = 0x1060_4100;

/// What `oracle/groups/window_system.c` reports of a control in the encyclopedia's chain.
fn pedia_control_number(control: FarPointer) -> u8 {
    match control.0 {
        MINIMIZE_BUTTON_ADDRESS => 1,
        PEDIA_CLOSE_BUTTON_ADDRESS => 2,
        _ => 0,
    }
}

type MakePedia =
    fn(&mut Game, &mut NotingSystem, &mut Controls, NewPediaWindow, i8, Option<&Screen>);

/// The encyclopedia's window set up with what a case gives.
struct PediaMaking {
    window: u32,
    main_window: u32,
    parent_window: u32,
    modal: i8,
    port_width: i16,
    draw_color: u8,
    desktop: Rect,
    picture: (i16, i16),
    answer: u32,
}

impl PediaMaking {
    fn extend_case(&self, bytes: &mut Vec<u8>) {
        bytes.extend(self.window.to_le_bytes());
        bytes.extend(self.main_window.to_le_bytes());
        bytes.extend(self.parent_window.to_le_bytes());
        bytes.push(self.modal as u8);
        bytes.extend(self.port_width.to_le_bytes());
        bytes.push(self.draw_color);
        extend_with_edges(bytes, self.desktop);
        bytes.extend(self.picture.0.to_le_bytes());
        bytes.extend(self.picture.1.to_le_bytes());
        bytes.extend(self.answer.to_le_bytes());
    }

    /// Sets the window up with `make` as the oracle's runner does, and gives its answer.
    fn ported_answer(&self, make: MakePedia) -> Vec<u8> {
        const UNTOUCHED: u8 = 0x5a;
        let untouched_word = i16::from_le_bytes([UNTOUCHED; 2]);
        let mut game = Game::blank();
        game.main_window = Screen {
            window: WindowRef(self.main_window),
            ..Screen::default()
        };
        game.game_palette = colors_of_palette(CHILD_GAME_PALETTE);
        game.draw_color = self.draw_color;
        let mut child = ChildWindowParts {
            window: game_window_of_all_bytes(UNTOUCHED),
            frame: ChildWindow::default(),
            message: OwnMessage::BLANK,
            minimize_button: ImageButton::default(),
        };
        child.window.screen.window = WindowRef(self.window);
        child.window.dialog.first_control = FarPointer::NONE;
        child.window.port.width = self.port_width;
        let mut entries = PediaEntries::new();
        entries.chosen = untouched_word;
        entries.count = untouched_word;
        entries.page = untouched_word;
        let mut object = PediaWindowObject {
            child,
            close_button: ImageButton::default(),
            scroll_bar: ScrollBar::default(),
            list_port: picture_on(PEDIA_LIST_SURFACE),
            entries,
            window: PediaWindow {
                kind: untouched_word,
                category: untouched_word,
                scroll_bar_made: UNTOUCHED as i8,
                modal: UNTOUCHED as i8,
                initialised: UNTOUCHED as i8,
            },
        };
        let mut title = [UNTOUCHED; CHILD_TITLE_BYTES];
        let parent = Screen {
            window: WindowRef(self.parent_window),
            ..Screen::default()
        };
        let mut system = noting_system(self.answer);
        system.desktop = self.desktop;
        system.pair = self.picture;
        let mut controls = Controls::default();
        make(
            &mut game,
            &mut system,
            &mut controls,
            NewPediaWindow {
                object: &mut object,
                title: &mut title,
                address: INITIALISED_SCREEN_AT,
                minimize_button_address: FarPointer(MINIMIZE_BUTTON_ADDRESS),
                close_button_address: FarPointer(PEDIA_CLOSE_BUTTON_ADDRESS),
            },
            self.modal,
            Some(&parent),
        );

        let pedia = &object.window;
        let mut bytes = Vec::new();
        for number in [
            pedia.category,
            pedia.kind,
            object.entries.chosen,
            object.entries.count,
            object.entries.page,
        ] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.push(pedia.scroll_bar_made as u8);
        bytes.push(pedia.modal as u8);
        bytes.push(pedia.initialised as u8);
        bytes.push(object.child.window.dialog.keyboard_nav as u8);
        bytes.extend(title);
        let frame = &object.child.frame;
        bytes.extend(frame.placement_window.to_le_bytes());
        bytes.push(frame.without_minimize_button as u8);
        bytes.push(pedia_control_number(
            object.child.window.dialog.first_control,
        ));
        let after_minimize_button = controls
            .get(FarPointer(MINIMIZE_BUTTON_ADDRESS))
            .map_or(FarPointer::NONE, |button| button.next);
        bytes.push(pedia_control_number(after_minimize_button));
        let close = controls
            .get(FarPointer(PEDIA_CLOSE_BUTTON_ADDRESS))
            .copied()
            .expect("the close button is made");
        bytes.extend(close.kind.to_le_bytes());
        bytes.extend(close.id.to_le_bytes());
        bytes.extend(close.system_window.to_le_bytes());
        bytes.push(u8::from(
            close.window == WindowRef(INITIALISED_SCREEN_AT.0 + 0x26),
        ));
        bytes.push(u8::from(
            object.close_button.on_click == PEDIA_WIN_ON_OKCLICK,
        ));
        extend_with_edges(&mut bytes, close.area);
        bytes.push(u8::from(close.next == FarPointer::NONE));
        extend_with_calls(&mut bytes, &system);
        bytes
    }
}

/// Windows opened to be answered first and not, among windows, main windows and parents
/// that are and are not none, ports of different widths, drawing colours at the ends of a
/// byte, and system answers that do and do not make what is asked.
fn assert_pedia_making_matches(routine: &str, make: MakePedia) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut variant = 0;
    for modal in [0i8, 1, -1] {
        for window in WINDOWS {
            for answer in ANSWERS {
                variant += 1;
                let making = PediaMaking {
                    window,
                    main_window: cycled(&WINDOWS, variant + 1),
                    parent_window: cycled(&WINDOWS, variant + 2),
                    modal,
                    port_width: cycled(&[0, 640, -1], variant),
                    draw_color: cycled(&[0, 0x80, 0xff], variant + 1),
                    desktop: cycled(&DESKTOPS, variant),
                    picture: cycled(&[(0, 0), (40, 96), (-1, i16::MAX)], variant),
                    answer,
                };
                making.extend_case(&mut oracle_input);
                ported_results.extend(making.ported_answer(make));
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn pedia_win_init_matches_the_original() {
    assert_pedia_making_matches("PediaWin_Init", pedia_win_init);
}

#[test]
fn pedia_win_init_default_matches_the_original() {
    assert_pedia_making_matches(
        "PediaWin_Init_default",
        |game, system, controls, pedia, _, _| {
            pedia_win_init_default(game, system, controls, pedia);
        },
    );
}

type MakeChild = fn(
    &mut Game,
    &mut NotingSystem,
    &mut Controls,
    NewChildWindow,
    &ChildWindowLook,
    Option<&Screen>,
);

/// A child window made with what a case gives.
struct ChildMaking {
    window: u32,
    main_window: u32,
    parent_window: Option<u32>,
    title: &'static [u8],
    placement_window: i16,
    place: ScreenBox,
    style: i16,
    saves_placement: i8,
    without_minimize_button: i8,
    port_width: i16,
    count: i16,
    placed: [i16; PLACED_WINDOWS],
    parent_size: Rect,
    picture: (i16, i16),
    answer: u32,
}

impl ChildMaking {
    fn extend_case(&self, bytes: &mut Vec<u8>) {
        let mut title_bytes = [0u8; TITLE_BYTES];
        title_bytes[..self.title.len()].copy_from_slice(self.title);
        bytes.extend(self.window.to_le_bytes());
        bytes.extend(self.main_window.to_le_bytes());
        bytes.extend(self.parent_window.unwrap_or(0).to_le_bytes());
        bytes.push(u8::from(self.parent_window.is_some()));
        bytes.extend(title_bytes);
        for number in [
            self.placement_window,
            self.place.x,
            self.place.y,
            self.place.width,
            self.place.height,
            self.style,
        ] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.push(self.saves_placement as u8);
        bytes.push(self.without_minimize_button as u8);
        bytes.extend(self.port_width.to_le_bytes());
        bytes.extend(self.count.to_le_bytes());
        for number in self.placed {
            bytes.extend(number.to_le_bytes());
        }
        extend_with_edges(bytes, self.parent_size);
        bytes.extend(self.picture.0.to_le_bytes());
        bytes.extend(self.picture.1.to_le_bytes());
        bytes.extend(self.answer.to_le_bytes());
    }

    /// Makes the child window with `make` as the oracle's runner does, and gives its
    /// answer.
    fn ported_answer(&self, make: MakeChild) -> Vec<u8> {
        const UNTOUCHED: u8 = 0x5a;
        let button_address = FarPointer(MINIMIZE_BUTTON_ADDRESS);
        let mut game = Game::blank();
        game.prefs = patterned_prefs();
        game.prefs.count = self.count;
        for (entry, placement) in game.prefs.placements.iter_mut().enumerate() {
            placement.window = self
                .placed
                .get(entry)
                .copied()
                .unwrap_or(UNPLACED_WINDOW + entry as i16);
        }
        game.main_window = Screen {
            window: WindowRef(self.main_window),
            ..Screen::default()
        };
        game.game_palette = colors_of_palette(CHILD_GAME_PALETTE);
        let mut parts = ChildWindowParts {
            window: game_window_of_all_bytes(UNTOUCHED),
            frame: ChildWindow::default(),
            message: OwnMessage::BLANK,
            minimize_button: ImageButton::default(),
        };
        parts.window.screen.window = WindowRef(self.window);
        parts.window.dialog.first_control = FarPointer::NONE;
        parts.window.port.width = self.port_width;
        let mut title = [UNTOUCHED; CHILD_TITLE_BYTES];
        let parent = self.parent_window.map(|window| Screen {
            window: WindowRef(window),
            ..Screen::default()
        });
        let mut system = noting_system(self.answer);
        system.desktop = self.parent_size;
        system.pair = self.picture;
        let mut controls = Controls::default();
        make(
            &mut game,
            &mut system,
            &mut controls,
            NewChildWindow {
                parts: &mut parts,
                title: &mut title,
                address: INITIALISED_SCREEN_AT,
                minimize_button_address: button_address,
            },
            &ChildWindowLook {
                title: self.title,
                placement_window: self.placement_window,
                place: self.place,
                style: self.style,
                saves_placement: self.saves_placement,
                without_minimize_button: self.without_minimize_button,
            },
            parent.as_ref(),
        );

        let frame = &parts.frame;
        let screen = &parts.window.screen;
        let untouched_word = i16::from_le_bytes([UNTOUCHED; 2]);
        let untouched_button = Control {
            kind: untouched_word,
            id: untouched_word,
            system_window: untouched_word,
            area: Rect {
                left: untouched_word,
                top: untouched_word,
                right: untouched_word,
                bottom: untouched_word,
            },
            ..Control::default()
        };
        let button = controls
            .get(button_address)
            .copied()
            .unwrap_or(untouched_button);
        let mut bytes = Vec::new();
        extend_with_prefs(&mut bytes, &game.prefs);
        bytes.extend(frame.placement_window.to_le_bytes());
        bytes.push(frame.saves_placement as u8);
        bytes.push(frame.without_minimize_button as u8);
        bytes.extend(frame.message_timer.to_le_bytes());
        bytes.extend(frame.queued_messages.to_le_bytes());
        bytes.extend(title);
        bytes.extend(frame.tile_width.to_le_bytes());
        bytes.extend(frame.tile_height.to_le_bytes());
        extend_with_edges(&mut bytes, frame.rect);
        let table = &parts.window.table.handlers;
        bytes.push(u8::from(parts.window.game.relayout == COL_CHILD_DRAW_ALL));
        bytes.push(u8::from(table[Event::Move as usize] == COL_CHILD_ON_MOVE));
        bytes.push(u8::from(table[Event::Size as usize] == COL_CHILD_ON_SIZE));
        bytes.push(u8::from(
            parts.minimize_button.on_click == COL_CHILD_MIN_BUTTON,
        ));
        bytes.extend(screen.window.0.to_le_bytes());
        bytes.extend(screen.style.to_le_bytes());
        bytes.push(u8::from(screen.color_table == GAME_PALETTE_AT));
        bytes.push(u8::from(
            parts.window.dialog.first_control == button_address,
        ));
        bytes.extend(button.kind.to_le_bytes());
        bytes.extend(button.id.to_le_bytes());
        bytes.extend(button.system_window.to_le_bytes());
        bytes.push(u8::from(
            button.window == WindowRef(INITIALISED_SCREEN_AT.0 + 0x26),
        ));
        extend_with_edges(&mut bytes, button.area);
        extend_with_calls(&mut bytes, &system);
        bytes
    }
}

/// Each window, among them none, with and without a parent and a button that makes it
/// small, with either byte that says there is none; placements kept and not, with either
/// byte that says they are, for a window placed first, placed later and not placed;
/// titles empty, long and short; styles that add nothing, a bit and every bit; ports and
/// pictures of a few widths.
///
/// Left out: titles that do not fit the window's copy, where the original writes past it,
/// and places whose frame passes 16 bits, which the oracle's wider `int` would not wrap.
fn assert_child_making_matches(routine: &str, make: MakeChild) {
    const WITHOUT_BUTTON_BYTES: [i8; 3] = [0, 1, -1];
    const KEPT_BYTES: [i8; 3] = [0, 1, -1];
    const PLACEMENTS: [(i16, [i16; PLACED_WINDOWS]); 3] =
        [(0, [5, 1, 5]), (3, [1, 5, 1]), (3, [9, 9, 9])];
    const STYLES: [i16; 3] = [0, 0x10, -1];
    const PLACES: [ScreenBox; 2] = [
        ScreenBox {
            x: 10,
            y: 20,
            width: 300,
            height: 200,
        },
        ScreenBox {
            x: -1,
            y: -1,
            width: 0,
            height: 0,
        },
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut variant = 0;
    for window in WINDOWS {
        for has_parent in [false, true] {
            for without_minimize_button in WITHOUT_BUTTON_BYTES {
                for saves_placement in KEPT_BYTES {
                    for (count, placed) in PLACEMENTS {
                        variant += 1;
                        let making = ChildMaking {
                            window,
                            main_window: 0x1060_7c00,
                            parent_window: has_parent.then_some(cycled(&WINDOWS, variant + 1)),
                            title: cycled(&TITLES, variant),
                            placement_window: 5,
                            place: cycled(&PLACES, variant),
                            style: cycled(&STYLES, variant),
                            saves_placement,
                            without_minimize_button,
                            port_width: cycled(&[0x5a5a, 0x150, 0], variant),
                            count,
                            placed,
                            parent_size: cycled(&DESKTOPS, variant),
                            picture: cycled(&[(16, 24), (0, 0)], variant),
                            answer: cycled(&ANSWERS, variant),
                        };
                        making.extend_case(&mut oracle_input);
                        ported_results.extend(making.ported_answer(make));
                    }
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn col_child_init_cwin_style_ncparent_matches_the_original() {
    assert_child_making_matches(
        "ColChild_InitCWin_style_ncparent",
        col_child_init_cwin_style_ncparent,
    );
}

#[test]
fn col_child_init_cwin_style_nc_matches_the_original() {
    assert_child_making_matches(
        "ColChild_InitCWin_style_nc",
        |game, system, controls, child, look, _| {
            col_child_init_cwin_style_nc(game, system, controls, child, look);
        },
    );
}

#[test]
fn col_child_init_cwin_matches_the_original() {
    assert_child_making_matches(
        "ColChild_InitCWin",
        |game, system, controls, child, look, _| {
            col_child_init_cwin(game, system, controls, child, look);
        },
    );
}

#[test]
fn col_child_init_cwin_nc_matches_the_original() {
    assert_child_making_matches(
        "ColChild_InitCWin_nc",
        |game, system, controls, child, look, _| {
            col_child_init_cwin_nc(game, system, controls, child, look);
        },
    );
}

#[test]
fn col_child_init_cwin_style_matches_the_original() {
    assert_child_making_matches(
        "ColChild_InitCWin_style",
        |game, system, controls, child, look, _| {
            col_child_init_cwin_style(game, system, controls, child, look);
        },
    );
}

#[test]
fn col_child_init_cwin_nc_parent_matches_the_original() {
    assert_child_making_matches("ColChild_InitCWin_nc_parent", col_child_init_cwin_nc_parent);
}

#[test]
#[should_panic(expected = "ColChild_InitCWin_style_ncparent")]
fn a_child_title_past_its_copy_is_refused() {
    let making = ChildMaking {
        window: 0,
        main_window: 0,
        parent_window: None,
        title: &[b'a'; CHILD_TITLE_BYTES],
        placement_window: 5,
        place: ScreenBox {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        },
        style: 0,
        saves_placement: 0,
        without_minimize_button: 1,
        port_width: 0,
        count: 0,
        placed: [0; PLACED_WINDOWS],
        parent_size: Rect::default(),
        picture: (0, 0),
        answer: 0,
    };
    making.ported_answer(col_child_init_cwin_style_ncparent);
}

/// Where the colony window's controls are, in the order the object holds them.
const COLONY_WINDOW_CONTROLS: ColonyWindowControls<FarPointer> = ColonyWindowControls {
    minimize: FarPointer(MINIMIZE_BUTTON_ADDRESS),
    region: FarPointer(0x1060_4100),
    panel_buttons: [
        FarPointer(0x1060_4200),
        FarPointer(0x1060_4300),
        FarPointer(0x1060_4400),
    ],
    buy: FarPointer(0x1060_4500),
    change: FarPointer(0x1060_4600),
    exit: FarPointer(0x1060_4700),
};
/// Matches `oracle/groups/window_system.c`: the surfaces of the colony window's pictures.
const COLONY_BACKGROUND_SURFACE: u32 = 0x0b0b_0006;
const COLONY_TERRAIN_SURFACE: u32 = 0x0b0b_0007;

fn end_colony_window(system: &mut NotingSystem, objects: &mut Objects, given: &Given) -> Outcome {
    let addresses = COLONY_WINDOW_CONTROLS;
    let mut order = vec![addresses.minimize, addresses.region];
    order.extend(addresses.panel_buttons);
    order.extend([addresses.buy, addresses.change, addresses.exit]);
    let (child, mut controls) = child_window_with_controls_to_end(objects, given, &order);
    let mut window = ColonyWindowParts {
        child,
        background: picture_on(COLONY_BACKGROUND_SURFACE),
        terrain: picture_on(COLONY_TERRAIN_SURFACE),
        panel_buttons: [image_button_to_end(); COLONY_PANEL_BUTTONS],
        buy_button: Button::default(),
        change_button: Button::default(),
        exit_button: image_button_to_end(),
    };
    colony_win_dtor(system, &mut controls, &mut window, &addresses);
    keep_game_window(objects, &window.child.window);
    first_control_among(window.child.window.dialog.first_control, &order)
}

/// Where the music panel's controls are, in the order the object holds them.
const MUSIC_PANEL_CONTROLS: MusicPanelControls<FarPointer> = MusicPanelControls {
    minimize: FarPointer(MINIMIZE_BUTTON_ADDRESS),
    pause: FarPointer(0x1060_4100),
    play: FarPointer(0x1060_4200),
    track_up: FarPointer(0x1060_4300),
    track_down: FarPointer(0x1060_4400),
    stop: FarPointer(0x1060_4500),
    spare: FarPointer(0x1060_4600),
    close: FarPointer(0x1060_4700),
};

fn end_music_panel(system: &mut NotingSystem, objects: &mut Objects, given: &Given) -> Outcome {
    let addresses = MUSIC_PANEL_CONTROLS;
    let order = [
        addresses.minimize,
        addresses.pause,
        addresses.play,
        addresses.track_up,
        addresses.track_down,
        addresses.stop,
        addresses.spare,
        addresses.close,
    ];
    let (child, mut controls) = child_window_with_controls_to_end(objects, given, &order);
    let mut window = MusicPanelParts {
        child,
        pause_button: image_button_to_end(),
        play_button: image_button_to_end(),
        track_up_button: image_button_to_end(),
        track_down_button: image_button_to_end(),
        stop_button: image_button_to_end(),
        spare_button: Button::default(),
        close_button: image_button_to_end(),
    };
    cdcontrol_win_dtor(system, &mut controls, &mut window, &addresses);
    keep_game_window(objects, &window.child.window);
    first_control_among(window.child.window.dialog.first_control, &order)
}

/// Where the encyclopedia window's controls are, in the order the object holds them.
const PEDIA_WINDOW_CONTROLS: PediaWindowControls<FarPointer> = PediaWindowControls {
    minimize: FarPointer(MINIMIZE_BUTTON_ADDRESS),
    close: FarPointer(0x1060_4100),
    scroll_bar: FarPointer(0x1060_4200),
};
/// Matches `oracle/groups/window_system.c`: the surface of the port the encyclopedia's
/// list is drawn on, and how many entries it counts before it is let go of.
const PEDIA_LIST_SURFACE: u32 = 0x0b0b_0008;
const PEDIA_ENTRIES_BEFORE_ENDING: i16 = 7;

/// Lets go of an encyclopedia window with an empty list, answering as the other child
/// windows do, with the count of its entries afterwards as the pair's first.
fn end_pedia_window(system: &mut NotingSystem, objects: &mut Objects, given: &Given) -> Outcome {
    let addresses = PEDIA_WINDOW_CONTROLS;
    let order = [addresses.minimize, addresses.close, addresses.scroll_bar];
    let (child, mut controls) = child_window_with_controls_to_end(objects, given, &order);
    let mut entries = PediaEntries::new();
    entries.count = PEDIA_ENTRIES_BEFORE_ENDING;
    let mut window = PediaWindowObject {
        child,
        close_button: image_button_to_end(),
        scroll_bar: ScrollBar::default(),
        list_port: picture_on(PEDIA_LIST_SURFACE),
        entries,
        window: PediaWindow::default(),
    };
    pedia_win_dtor(system, &mut controls, &mut window, &addresses);
    keep_game_window(objects, &window.child.window);
    Outcome {
        pair: (window.entries.count, 0),
        ..first_control_among(window.child.window.dialog.first_control, &order)
    }
}

/// Where the buttons that accept and cancel a choice are.
const ACCEPT_BUTTON_ADDRESS: u32 = 0x1030_4000;
const CANCEL_BUTTON_ADDRESS: u32 = 0x1030_4022;
/// Matches `oracle/groups/window_system.c`: the surface of a choice window's picture.
const CHOICE_PICTURE_SURFACE: u32 = 0x0b0b_0004;

type ChoiceWindowEnding =
    fn(&mut NotingSystem, &mut Controls, &mut ChoiceWindowParts, FarPointer, FarPointer);

/// Lets go of a choice window whose game window the objects hold, and whose buttons, the
/// accepting one first in the window's list and the cancelling one after it, are in the
/// window when the second number given is not nought. The accepting button has the first
/// number given as its handle and the third as its id; the cancelling one the objects'
/// handle and the id after it.
fn end_choice_window(
    system: &mut NotingSystem,
    objects: &mut Objects,
    given: &Given,
    end: ChoiceWindowEnding,
) -> Outcome {
    let accept_address = FarPointer(ACCEPT_BUTTON_ADDRESS);
    let cancel_address = FarPointer(CANCEL_BUTTON_ADDRESS);
    let mut window = ChoiceWindowParts {
        window: game_window_of(objects),
        accept_button: Button::default(),
        cancel_button: Button::default(),
        picture: picture_on(CHOICE_PICTURE_SURFACE),
    };
    window.window.dialog.first_control = accept_address;
    let button_window = if given.numbers[1] != 0 {
        WindowRef(WINDOW_OBJECT_ADDRESS)
    } else {
        WindowRef::NONE
    };
    let mut controls = Controls::default();
    controls.keep_at(
        accept_address,
        Control {
            id: given.numbers[2],
            window: button_window,
            system_window: given.numbers[0],
            next: cancel_address,
            ..Control::default()
        },
    );
    controls.keep_at(
        cancel_address,
        Control {
            id: given.numbers[2].wrapping_add(1),
            window: button_window,
            system_window: objects.button.system_window,
            ..Control::default()
        },
    );
    end(
        system,
        &mut controls,
        &mut window,
        accept_address,
        cancel_address,
    );
    keep_game_window(objects, &window.window);
    let first_control = window.window.dialog.first_control;
    number(match first_control {
        FarPointer::NONE => 0i16,
        _ if first_control == accept_address => 1,
        _ if first_control == cancel_address => 2,
        _ => 3,
    })
}

/// The game window whose drawing port and window object the objects hold.
fn game_window_of(objects: &Objects) -> GameWindowParts {
    GameWindowParts {
        port: objects.port,
        screen: objects.screen,
        table: EventTable::EMPTY,
        events: EventWindow::NOT_RUNNING,
        dialog: DialogWindow::default(),
        game: GameWindow::default(),
    }
}

fn keep_game_window(objects: &mut Objects, window: &GameWindowParts) {
    objects.port = window.port;
    objects.screen = window.screen;
}

const VARIANTS: usize = 12;
const WINDOWS: [u32; 3] = [0, 0x1048_d4d5, u32::MAX];
const DISABLED_BYTES: [i8; 3] = [0, 1, -1];
/// The last two have a high byte, which the colour behind a window and what the mouse
/// buttons are asked with lose; the low byte of the last is nought.
const NUMBERS: [i16; 5] = [0, 1, -1, 0x1fe, 0x100];
const LONG_NUMBERS: [u32; 3] = [0, 0x0001_8001, 0xfffe_7fff];
const TITLES: [&[u8]; 3] = [b"", b"Colonization", b"fifteen letters"];
const AREA: Rect = Rect {
    left: 3,
    top: -5,
    right: 640,
    bottom: 480,
};
/// Nought is the handle of a control without a window of its own.
const HANDLES: [i16; 4] = [0, 7, -3, 0x1234];
const ENABLED_NUMBERS: [i16; 4] = [0, 1, -1, 0x100];
/// None, some and all of the windows a list has room for, and a count below nought.
const LIST_COUNTS: [i16; 5] = [0, 3, 8, -1, 1];
/// As wide as the game's screen, one wider, one narrower and away from the left edge,
/// and without any width.
const DESKTOPS: [Rect; 4] = [
    Rect {
        left: 0,
        top: 0,
        right: 0x280,
        bottom: 480,
    },
    Rect {
        left: 0,
        top: 0,
        right: 0x281,
        bottom: 480,
    },
    Rect {
        left: 10,
        top: 20,
        right: 0x289,
        bottom: 600,
    },
    Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    },
];
const PAIRS: [(i16, i16); 3] = [(0, 0), (17, -4), (i16::MIN, i16::MAX)];
const ANSWERS: [u32; 3] = [0, 0x0001_8001, 0xfffe_7fff];

fn cycled<T: Copy>(values: &[T], variant: usize) -> T {
    values[variant % values.len()]
}

/// Each window with each variant of everything else; the values of a variant change
/// together, each list of them at its own pace.
fn assert_thunk_matches(routine: &str, thunk: Thunk) {
    assert_thunk_matches_answering(routine, thunk, &ANSWERS);
}

/// As `assert_thunk_matches`, with the system answering from the numbers given.
fn assert_thunk_matches_answering(routine: &str, thunk: Thunk, answers: &[u32]) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for window in WINDOWS {
        for variant in 0..VARIANTS {
            let disabled = cycled(&DISABLED_BYTES, variant);
            let given = Given {
                numbers: [
                    cycled(&NUMBERS, variant),
                    cycled(&NUMBERS, variant + 1),
                    cycled(&NUMBERS, variant + 3),
                ],
                long_number: cycled(&LONG_NUMBERS, variant),
                title: cycled(&TITLES, variant),
                area: (variant % 2 == 0).then_some(AREA),
            };
            let handle = cycled(&HANDLES, variant);
            let enabled = cycled(&ENABLED_NUMBERS, variant + 1);
            let list_count = cycled(&LIST_COUNTS, variant);
            let desktop = cycled(&DESKTOPS, variant);
            let system_pair = cycled(&PAIRS, variant + 1);
            let answer = cycled(answers, variant);
            let mut title_bytes = [0u8; TITLE_BYTES];
            title_bytes[..given.title.len()].copy_from_slice(given.title);
            oracle_input.extend(window.to_le_bytes());
            oracle_input.extend(disabled.to_le_bytes());
            for number in given.numbers {
                oracle_input.extend(number.to_le_bytes());
            }
            oracle_input.extend(given.long_number.to_le_bytes());
            oracle_input.extend(title_bytes);
            oracle_input.push(u8::from(given.area.is_some()));
            extend_with_edges(&mut oracle_input, AREA);
            for number in [handle, enabled, list_count] {
                oracle_input.extend(number.to_le_bytes());
            }
            extend_with_edges(&mut oracle_input, desktop);
            for number in [system_pair.0, system_pair.1] {
                oracle_input.extend(number.to_le_bytes());
            }
            oracle_input.extend(answer.to_le_bytes());

            let mut system = NotingSystem {
                calls: Vec::new(),
                answer,
                letter_width: 0,
                desktop,
                pair: system_pair,
                music_time: None,
                maximized: None,
                window_size: None,
                memory_locks: 0,
                files: NotedFileCalls::default(),
                cd_closings: 0,
                memory_unlocks: 0,
                picture_widths: None,
                picture_heights: None,
                made_ports_get_rows: false,
                marks_cut_pictures: false,
                disc: DiscPlayer::default(),
                mouse_looks: None,
                clicked_button: 0,
                focus_object: None,
            };
            let mut objects = Objects {
                screen: Screen {
                    window: WindowRef(window),
                    color_table: FarPointer::NONE,
                    disabled,
                    ..Screen::default()
                },
                port: Port {
                    window: WindowRef(given.long_number),
                    bounds: desktop,
                    ..Port::default()
                },
                control: Control {
                    system_window: handle,
                    ..Control::default()
                },
                button: Button {
                    system_window: handle,
                    action: Handler::NONE,
                    enabled,
                    color: 0,
                },
                menu: Menu { handle },
                font: Font { handle, height: 0 },
                list: ListWindow {
                    count: list_count,
                    item_windows: LISTED_WINDOWS.to_vec(),
                },
            };
            let outcome = thunk(&mut system, &mut objects, &given);
            ported_results.extend(outcome.result.to_le_bytes());
            ported_results.extend(outcome.pair.0.to_le_bytes());
            ported_results.extend(outcome.pair.1.to_le_bytes());
            ported_results.extend(objects.screen.window.0.to_le_bytes());
            ported_results.extend(objects.screen.disabled.to_le_bytes());
            ported_results.extend(objects.button.enabled.to_le_bytes());
            ported_results.push(system.calls.len() as u8);
            let mut noted_bytes = Vec::new();
            for noted in system.calls.iter().take(NOTED_CALLS) {
                extend_with_noted_call(&mut noted_bytes, noted);
            }
            noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
            ported_results.extend(noted_bytes);
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Matches the dialog windows with a chain of controls of `oracle/groups/window_system.c`.
const CHAINED_CONTROLS: usize = 3;
const CHAIN_ADDRESS: u32 = 0x1060_4000;
const CONTROL_SPACING: u32 = 0x20;
const FIRST_CHAINED_HANDLE: i16 = 0x2a0;

fn address_of_chained_control(which: Option<usize>) -> FarPointer {
    which.map_or(FarPointer::NONE, |which| {
        FarPointer(CHAIN_ADDRESS + CONTROL_SPACING * which as u32)
    })
}

fn chained_control_at(address: FarPointer) -> i16 {
    ((address.0 - CHAIN_ADDRESS) / CONTROL_SPACING) as i16
}

fn chain_byte(which: Option<usize>) -> u8 {
    which.map_or(0xff, |which| which as u8)
}

/// Every order in which some of the chained controls, each once at most, can follow one
/// another from a window's first control.
///
/// Left out: chains that come back to a control already passed, which the original
/// follows for ever when no control on them takes the keyboard.
fn every_chain() -> Vec<Vec<usize>> {
    let mut chains = vec![Vec::new()];
    let mut grown_from = 0;
    while grown_from < chains.len() {
        for added in 0..CHAINED_CONTROLS {
            if !chains[grown_from].contains(&added) {
                let mut longer = chains[grown_from].clone();
                longer.push(added);
                chains.push(longer);
            }
        }
        grown_from += 1;
    }
    chains
}

type FocusRoutine = fn(&mut NotingSystem, &Controls, &Screen, &DialogWindow);

/// A dialog window with a chain of controls: the bytes the oracle's `read_focus_case`
/// reads for it, and the parts the ported routines are given.
struct ChainedWindow {
    case_bytes: Vec<u8>,
    controls: Controls,
    screen: Screen,
    dialog: DialogWindow,
}

/// Every chain of controls, with each control taking the keyboard when the window opens or
/// not, and the keys moving between the controls or not.
fn every_chained_window() -> Vec<ChainedWindow> {
    const FOCUS_BYTES: [i8; 3] = [0, 1, -128];
    const KEYBOARD_NAV_BYTES: [i8; 3] = [0, 1, -1];
    let mut windows = Vec::new();
    for (chain_number, chain) in every_chain().iter().enumerate() {
        for focus_pattern in 0..FOCUS_BYTES.len().pow(CHAINED_CONTROLS as u32) {
            for keyboard_nav in KEYBOARD_NAV_BYTES {
                let initial_focus_of = |which: usize| {
                    FOCUS_BYTES
                        [focus_pattern / FOCUS_BYTES.len().pow(which as u32) % FOCUS_BYTES.len()]
                };
                let screen = Screen {
                    window: WindowRef(cycled(&WINDOWS, chain_number + focus_pattern)),
                    color_table: FarPointer::NONE,
                    disabled: cycled(&DISABLED_BYTES, focus_pattern),
                    ..Screen::default()
                };
                windows.push(chained_window(
                    screen,
                    keyboard_nav,
                    chain,
                    initial_focus_of,
                ));
            }
        }
    }
    windows
}

fn chained_window(
    screen: Screen,
    keyboard_nav: i8,
    chain: &[usize],
    initial_focus_of: impl Fn(usize) -> i8,
) -> ChainedWindow {
    let first = chain.first().copied();
    let next_of = |which: usize| {
        let place = chain.iter().position(|&chained| chained == which)?;
        chain.get(place + 1).copied()
    };
    let mut case_bytes = Vec::new();
    case_bytes.extend(screen.window.0.to_le_bytes());
    case_bytes.extend(screen.disabled.to_le_bytes());
    case_bytes.extend(keyboard_nav.to_le_bytes());
    case_bytes.push(chain_byte(first));
    case_bytes.extend((0..CHAINED_CONTROLS).map(|which| chain_byte(next_of(which))));
    case_bytes.extend((0..CHAINED_CONTROLS).map(|which| initial_focus_of(which) as u8));

    let mut controls = Controls::default();
    for which in 0..CHAINED_CONTROLS {
        controls.keep_at(
            address_of_chained_control(Some(which)),
            Control {
                next: address_of_chained_control(next_of(which)),
                initial_focus: initial_focus_of(which),
                system_window: FIRST_CHAINED_HANDLE + which as i16,
                ..Control::default()
            },
        );
    }
    let dialog = DialogWindow {
        first_control: address_of_chained_control(first),
        keyboard_nav,
        ..DialogWindow::default()
    };
    ChainedWindow {
        case_bytes,
        controls,
        screen,
        dialog,
    }
}

/// What the oracle's `write_system_answer` writes for a routine that gives nothing, done on
/// a window with no button.
fn system_answer_of(screen: &Screen, system: &NotingSystem) -> Vec<u8> {
    let mut answer = Vec::new();
    answer.extend(0i32.to_le_bytes());
    answer.extend([0u8; 4]);
    answer.extend(screen.window.0.to_le_bytes());
    answer.extend(screen.disabled.to_le_bytes());
    answer.extend(0i16.to_le_bytes());
    answer.push(system.calls.len() as u8);
    let mut noted_bytes = Vec::new();
    for noted in system.calls.iter().take(NOTED_CALLS) {
        extend_with_noted_call(&mut noted_bytes, noted);
    }
    noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
    answer.extend(noted_bytes);
    answer
}

fn assert_focus_matches(routine: &str, ported_routine: FocusRoutine) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chained in every_chained_window() {
        oracle_input.extend(&chained.case_bytes);
        let mut system = quiet_system();
        ported_routine(
            &mut system,
            &chained.controls,
            &chained.screen,
            &chained.dialog,
        );
        ported_results.extend(system_answer_of(&chained.screen, &system));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Match the routines called back of `oracle/groups/window_system.c`.
const RELAYOUT_HANDLER: Handler = Handler(1);
const REPAINT_HANDLER: Handler = Handler(2);
const RESIZE_HANDLER: Handler = Handler(3);
/// How far into a game window its dialog window is, which is where the original points
/// for the window whose event is being handled.
const DIALOG_PLACE_IN_A_GAME_WINDOW: u32 = 0x26;

/// The map window, in the parts the routines are given.
struct ChildParts {
    game_window: GameWindow,
    child: ChildWindow,
    map_window: MapWindow,
    port: Port,
    screen: Screen,
}

impl ChildParts {
    fn as_the_games_map_window(&self) -> MapWindowObject {
        MapWindowObject {
            game_window: self.game_window,
            child: self.child,
            map: self.map_window,
            port: self.port,
            screen: self.screen,
        }
    }

    fn for_redrawing(&self) -> MapWindowParts<'_> {
        MapWindowParts {
            window_object: MAP_WINDOW_OBJECT,
            window: &self.game_window,
            port: &self.port,
            screen: &self.screen,
        }
    }
}

/// Gives what the routine gives, nought where it gives nothing.
type HandlerRoutine = fn(&mut Game, &mut NotingSystem, &mut ChildParts, (i16, i16)) -> i16;

const HANDLER_ROUTINES: [(&str, HandlerRoutine); 12] = [
    ("call_relayout_handler", |_, system, parts, _| {
        call_relayout_handler(system, &parts.game_window);
        0
    }),
    ("call_repaint_handler", |_, system, parts, _| {
        call_repaint_handler(system, &parts.child);
        0
    }),
    (
        "call_handler_slot_1894",
        |_, system, parts, (size_code, _)| {
            call_handler_slot_1894(system, &parts.child, size_code);
            0
        },
    ),
    ("GameWin_Redraw", |game, system, parts, _| {
        game_win_redraw(
            game,
            system,
            MAP_WINDOW_OBJECT,
            &parts.game_window,
            &parts.port,
            &parts.screen,
        );
        0
    }),
    ("MapWin_Recenter", |game, system, parts, (x, y)| {
        map_win_recenter(game, system, &parts.for_redrawing(), x, y);
        0
    }),
    ("MapWin_Reposition", |game, system, parts, (x, y)| {
        let map_window = parts.map_window;
        map_win_reposition(game, system, &parts.for_redrawing(), &map_window, x, y);
        0
    }),
    ("MapWin_ShowMap_all", |_, system, parts, _| {
        map_win_show_map_all(system, &parts.port, &parts.screen);
        0
    }),
    ("recenter_map_on_cursor", |game, system, parts, _| {
        game.map_window = parts.as_the_games_map_window();
        recenter_map_on_cursor(game, system);
        0
    }),
    ("ShowMap", |game, system, parts, _| {
        game.map_window = parts.as_the_games_map_window();
        show_map(game, system);
        0
    }),
    ("MapWin_ZoomIn", |game, system, parts, _| {
        let mut map_window = parts.map_window;
        let zoom = map_win_zoom_in(game, system, &parts.for_redrawing(), &mut map_window);
        parts.map_window = map_window;
        zoom
    }),
    ("MapWin_SetZoom", |game, system, parts, (zoom_before, _)| {
        let zoom_asked_for = parts.map_window.zoom;
        let mut map_window = MapWindow {
            zoom: zoom_before,
            ..parts.map_window
        };
        map_win_set_zoom(
            game,
            system,
            &parts.for_redrawing(),
            &mut map_window,
            zoom_asked_for,
        );
        parts.map_window = map_window;
        0
    }),
    ("MapWin_ZoomOut", |game, system, parts, _| {
        let mut map_window = parts.map_window;
        let zoom = map_win_zoom_out(game, system, &parts.for_redrawing(), &mut map_window);
        parts.map_window = map_window;
        zoom
    }),
];

#[test]
fn each_routine_that_calls_a_window_back_matches_the_original() {
    fn named(is_named: bool, handler: Handler) -> Handler {
        if is_named {
            handler
        } else {
            Handler::NONE
        }
    }

    /// The zooms at, next to and past where zooming in and out stop.
    const ZOOMS: [i16; 10] = [-6, -5, -4, -3, 0, 3, 4, 5, 6, 0x100];

    for (routine, ported_routine) in HANDLER_ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for named_handlers in 0..8usize {
            for (variant, zoom) in ZOOMS.into_iter().enumerate() {
                let size_code = cycled(&NUMBERS, variant);
                let second_number = cycled(&NUMBERS, variant + 2);
                let has_relayout = named_handlers & 1 != 0;
                let has_repaint = named_handlers & 2 != 0;
                let has_resize = named_handlers & 4 != 0;
                let window = cycled(&WINDOWS, variant + named_handlers);
                let surface = cycled(&LONG_NUMBERS, variant);
                let bounds = cycled(&DESKTOPS, variant + named_handlers);
                oracle_input.extend(window.to_le_bytes());
                oracle_input.extend(surface.to_le_bytes());
                oracle_input.extend([has_relayout, has_repaint, has_resize].map(u8::from));
                for number in [size_code, second_number, zoom] {
                    oracle_input.extend(number.to_le_bytes());
                }
                extend_with_edges(&mut oracle_input, bounds);

                let mut parts = ChildParts {
                    game_window: GameWindow {
                        relayout: named(has_relayout, RELAYOUT_HANDLER),
                    },
                    child: ChildWindow {
                        repaint: named(has_repaint, REPAINT_HANDLER),
                        resize: named(has_resize, RESIZE_HANDLER),
                        ..ChildWindow::default()
                    },
                    map_window: MapWindow {
                        zoom,
                        ..MapWindow::default()
                    },
                    port: Port {
                        window: WindowRef(surface),
                        bounds,
                        ..Port::default()
                    },
                    screen: Screen {
                        window: WindowRef(window),
                        color_table: FarPointer::NONE,
                        disabled: 0,
                        ..Screen::default()
                    },
                };
                let mut game = Game::blank();
                game.cursor = MapCursor {
                    column: size_code,
                    row: second_number,
                };
                game.view.first_column = bounds.left;
                game.view.first_row = bounds.top;
                let mut system = NotingSystem {
                    calls: Vec::new(),
                    answer: 0,
                    letter_width: 0,
                    desktop: DESKTOPS[0],
                    pair: (0, 0),
                    music_time: None,
                    maximized: None,
                    window_size: None,
                    memory_locks: 0,
                    files: NotedFileCalls::default(),
                    cd_closings: 0,
                    memory_unlocks: 0,
                    picture_widths: None,
                    picture_heights: None,
                    made_ports_get_rows: false,
                    marks_cut_pictures: false,
                    disc: DiscPlayer::default(),
                    mouse_looks: None,
                    clicked_button: 0,
                    focus_object: None,
                };
                let result = ported_routine(
                    &mut game,
                    &mut system,
                    &mut parts,
                    (size_code, second_number),
                );
                for number in [
                    result,
                    parts.map_window.zoom,
                    game.view.center_column,
                    game.view.center_row,
                ] {
                    ported_results.extend(number.to_le_bytes());
                }
                let place_in_the_object = if game.event_window == MAP_WINDOW_OBJECT {
                    DIALOG_PLACE_IN_A_GAME_WINDOW
                } else {
                    game.event_window.0
                };
                ported_results.extend(place_in_the_object.to_le_bytes());
                ported_results.push(system.calls.len() as u8);
                let mut noted_bytes = Vec::new();
                for noted in system.calls.iter().take(NOTED_CALLS) {
                    extend_with_noted_call(&mut noted_bytes, noted);
                }
                noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
                ported_results.extend(noted_bytes);
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Frames at and away from the window's corner and one turned inside out, with parts that
/// start before, in and past each frame and end before, at and past its width and height,
/// so that a part is copied whole, cut short, and not at all.
///
/// Left out: edges past a few thousand either way, whose sums the oracle's wider `int`
/// would not wrap as the original's does.
#[test]
fn map_win_show_map_matches_the_original() {
    const FRAMES: [Rect; 3] = [
        Rect {
            left: 10,
            top: 32,
            right: 110,
            bottom: 82,
        },
        Rect {
            left: 0,
            top: 0,
            right: 100,
            bottom: 50,
        },
        Rect {
            left: 40,
            top: 20,
            right: 30,
            bottom: 10,
        },
    ];
    const STARTS: [i16; 6] = [-20, 0, 1, 49, 99, 300];
    const LENGTHS: [i16; 7] = [-30, 0, 1, 50, 51, 100, 621];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut variant = 0;
    for frame in FRAMES {
        for x in STARTS {
            for width in LENGTHS {
                for y in STARTS {
                    for height in LENGTHS {
                        variant += 1;
                        let window = cycled(&WINDOWS, variant);
                        let surface = cycled(&LONG_NUMBERS, variant);
                        oracle_input.extend(window.to_le_bytes());
                        oracle_input.extend(surface.to_le_bytes());
                        extend_with_edges(&mut oracle_input, frame);
                        for number in [x, y, width, height] {
                            oracle_input.extend(number.to_le_bytes());
                        }

                        let mut system = NotingSystem {
                            calls: Vec::new(),
                            answer: 0,
                            letter_width: 0,
                            desktop: DESKTOPS[0],
                            pair: (0, 0),
                            music_time: None,
                            maximized: None,
                            window_size: None,
                            memory_locks: 0,
                            files: NotedFileCalls::default(),
                            cd_closings: 0,
                            memory_unlocks: 0,
                            picture_widths: None,
                            picture_heights: None,
                            made_ports_get_rows: false,
                            marks_cut_pictures: false,
                            disc: DiscPlayer::default(),
                            mouse_looks: None,
                            clicked_button: 0,
                            focus_object: None,
                        };
                        map_win_show_map(
                            &mut system,
                            &ChildWindow {
                                rect: frame,
                                ..ChildWindow::default()
                            },
                            &Port {
                                window: WindowRef(surface),
                                ..Port::default()
                            },
                            &Screen {
                                window: WindowRef(window),
                                color_table: FarPointer::NONE,
                                disabled: 0,
                                ..Screen::default()
                            },
                            ScreenBox {
                                x,
                                y,
                                width,
                                height,
                            },
                        );
                        ported_results.push(system.calls.len() as u8);
                        let mut noted_bytes = Vec::new();
                        for noted in system.calls.iter().take(NOTED_CALLS) {
                            extend_with_noted_call(&mut noted_bytes, noted);
                        }
                        noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
                        ported_results.extend(noted_bytes);
                    }
                }
            }
        }
    }
    assert_matches_original("MapWin_ShowMap", &oracle_input, &ported_results);
}

/// A frame that starts away from the window's corner; a map window that shows the map
/// from its corner and from further in; squares of two sizes, one of no width and one of
/// a width below nought; boxes that start before, at and after the first square shown,
/// of no squares, of fewer than none, of one and of several.
///
/// Left out: squares and boxes whose products do not fit 16 bits, which the oracle's
/// wider `int` would not wrap as the original's does. Within 16 bits a box without width
/// or height is an empty area, which `MapWin_ShowMap` copies nothing of either, so these
/// cases do not tell the routine's own refusal of such a box from that one.
#[test]
fn show_map_region_matches_the_original() {
    const FRAME: Rect = Rect {
        left: 10,
        top: 32,
        right: 330,
        bottom: 232,
    };
    const FIRST_SQUARES: [(i16, i16); 2] = [(0, 0), (12, 7)];
    const SQUARE_SIZES: [(i16, i16); 4] = [(32, 32), (16, 20), (0, 32), (-8, 8)];
    const STARTS: [i16; 4] = [-1, 0, 3, 14];
    const COUNTS: [i16; 4] = [-2, 0, 1, 5];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut variant = 0;
    for first_square in FIRST_SQUARES {
        for square_size in SQUARE_SIZES {
            for column in STARTS {
                for row in STARTS {
                    for columns in COUNTS {
                        for rows in COUNTS {
                            variant += 1;
                            let window = cycled(&WINDOWS, variant);
                            let surface = cycled(&LONG_NUMBERS, variant);
                            let column = column + first_square.0;
                            let row = row + first_square.1;
                            oracle_input.extend(window.to_le_bytes());
                            oracle_input.extend(surface.to_le_bytes());
                            extend_with_edges(&mut oracle_input, FRAME);
                            for number in [
                                first_square.0,
                                first_square.1,
                                square_size.0,
                                square_size.1,
                                column,
                                row,
                                columns,
                                rows,
                            ] {
                                oracle_input.extend(number.to_le_bytes());
                            }

                            let mut game = Game::blank();
                            game.view.first_column = first_square.0;
                            game.view.first_row = first_square.1;
                            game.view.square_width = square_size.0;
                            game.view.square_height = square_size.1;
                            game.map_window = MapWindowObject {
                                child: ChildWindow {
                                    rect: FRAME,
                                    ..ChildWindow::default()
                                },
                                port: Port {
                                    window: WindowRef(surface),
                                    ..Port::default()
                                },
                                screen: Screen {
                                    window: WindowRef(window),
                                    color_table: FarPointer::NONE,
                                    disabled: 0,
                                    ..Screen::default()
                                },
                                ..MapWindowObject::default()
                            };
                            let mut system = NotingSystem {
                                calls: Vec::new(),
                                answer: 0,
                                letter_width: 0,
                                desktop: DESKTOPS[0],
                                pair: (0, 0),
                                music_time: None,
                                maximized: None,
                                window_size: None,
                                memory_locks: 0,
                                files: NotedFileCalls::default(),
                                cd_closings: 0,
                                memory_unlocks: 0,
                                picture_widths: None,
                                picture_heights: None,
                                made_ports_get_rows: false,
                                marks_cut_pictures: false,
                                disc: DiscPlayer::default(),
                                mouse_looks: None,
                                clicked_button: 0,
                                focus_object: None,
                            };
                            show_map_region(&game, &mut system, column, row, columns, rows);
                            ported_results.push(system.calls.len() as u8);
                            let mut noted_bytes = Vec::new();
                            for noted in system.calls.iter().take(NOTED_CALLS) {
                                extend_with_noted_call(&mut noted_bytes, noted);
                            }
                            noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
                            ported_results.extend(noted_bytes);
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("ShowMapRegion", &oracle_input, &ported_results);
}

/// Matches `oracle/groups/window_system.c`.
const MINI_WINDOW_MARK: u32 = 0x4d49;

type MiniClickRoutine = fn(&mut Game, &mut NotingSystem, &MiniWindowParts, i16, i16);

const MINI_CLICK_ROUTINES: [(&str, MiniClickRoutine); 2] = [
    ("MiniWin_LeftMouseClick", mini_win_left_mouse_click),
    ("MiniWin_RightMouseClick", |_, _, mini_window, x, y| {
        mini_win_right_mouse_click(mini_window.map_area, x, y)
    }),
];

/// Clicks on each edge of the small map's area, one past each edge and inside, with the
/// small map at and away from the area's corner and squares of sizes that do and do not
/// divide the distance, one of them less than nought.
///
/// Left out: a square size of nought, which the original divides by, and places whose
/// sums do not fit 16 bits.
#[test]
fn the_mini_window_click_routines_match_the_original() {
    const MAP_AREAS: [Rect; 2] = [
        Rect {
            left: 4,
            top: 20,
            right: 120,
            bottom: 164,
        },
        Rect {
            left: -3,
            top: 0,
            right: 0,
            bottom: 7,
        },
    ];
    const ORIGINS: [(i16, i16); 2] = [(0, 0), (3, 5)];
    const SQUARES: [(i16, i16); 3] = [(1, 1), (2, 3), (-4, 7)];

    for (routine, ported_routine) in MINI_CLICK_ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        let mut variant = 0;
        for map_area in MAP_AREAS {
            let columns = [
                map_area.left - 1,
                map_area.left,
                map_area.left + 2,
                map_area.right,
                map_area.right + 1,
            ];
            let rows = [
                map_area.top - 1,
                map_area.top,
                map_area.top + 6,
                map_area.bottom,
                map_area.bottom + 1,
            ];
            for x in columns {
                for y in rows {
                    for origin in ORIGINS {
                        for square in SQUARES {
                            variant += 1;
                            let has_relayout = variant % 2 == 0;
                            let map_window_window = cycled(&WINDOWS, variant);
                            let mini_window_window = cycled(&WINDOWS, variant + 1);
                            let surface = cycled(&LONG_NUMBERS, variant);
                            let bounds = cycled(&DESKTOPS, variant);
                            oracle_input.extend(map_window_window.to_le_bytes());
                            oracle_input.extend(surface.to_le_bytes());
                            oracle_input.extend([has_relayout, false, false].map(u8::from));
                            for number in [x, y, 0] {
                                oracle_input.extend(number.to_le_bytes());
                            }
                            extend_with_edges(&mut oracle_input, bounds);
                            oracle_input.extend(mini_window_window.to_le_bytes());
                            extend_with_edges(&mut oracle_input, map_area);
                            for number in [origin.0, origin.1, square.0, square.1] {
                                oracle_input.extend(number.to_le_bytes());
                            }

                            let mut game = Game::blank();
                            game.map_window = MapWindowObject {
                                game_window: GameWindow {
                                    relayout: if has_relayout {
                                        RELAYOUT_HANDLER
                                    } else {
                                        Handler::NONE
                                    },
                                },
                                port: Port {
                                    window: WindowRef(surface),
                                    bounds,
                                    ..Port::default()
                                },
                                screen: Screen {
                                    window: WindowRef(map_window_window),
                                    color_table: FarPointer::NONE,
                                    disabled: 0,
                                    ..Screen::default()
                                },
                                ..MapWindowObject::default()
                            };
                            game.mini_map = MiniMapLayout {
                                origin_x: origin.0,
                                origin_y: origin.1,
                                square_width: square.0,
                                square_height: square.1,
                            };
                            game.event_window = WindowRef(MINI_WINDOW_MARK);
                            let mut controls = Controls::default();
                            controls.keep_at(
                                address_of_chained_control(Some(0)),
                                Control {
                                    next: FarPointer::NONE,
                                    initial_focus: 1,
                                    ..Control::default()
                                },
                            );
                            let mini_window_screen = Screen {
                                window: WindowRef(mini_window_window),
                                color_table: FarPointer::NONE,
                                disabled: 0,
                                ..Screen::default()
                            };
                            let mini_window_dialog = DialogWindow {
                                first_control: address_of_chained_control(Some(0)),
                                keyboard_nav: 1,
                                ..DialogWindow::default()
                            };
                            let mut system = NotingSystem {
                                calls: Vec::new(),
                                answer: 0,
                                letter_width: 0,
                                desktop: DESKTOPS[0],
                                pair: (0, 0),
                                music_time: None,
                                maximized: None,
                                window_size: None,
                                memory_locks: 0,
                                files: NotedFileCalls::default(),
                                cd_closings: 0,
                                memory_unlocks: 0,
                                picture_widths: None,
                                picture_heights: None,
                                made_ports_get_rows: false,
                                marks_cut_pictures: false,
                                disc: DiscPlayer::default(),
                                mouse_looks: None,
                                clicked_button: 0,
                                focus_object: None,
                            };
                            ported_routine(
                                &mut game,
                                &mut system,
                                &MiniWindowParts {
                                    map_area: &map_area,
                                    controls: &controls,
                                    screen: &mini_window_screen,
                                    dialog: &mini_window_dialog,
                                },
                                x,
                                y,
                            );
                            for number in [0, 0, game.view.center_column, game.view.center_row] {
                                ported_results.extend(number.to_le_bytes());
                            }
                            let place_in_the_object = if game.event_window == MAP_WINDOW_OBJECT {
                                DIALOG_PLACE_IN_A_GAME_WINDOW
                            } else {
                                game.event_window.0
                            };
                            ported_results.extend(place_in_the_object.to_le_bytes());
                            ported_results.push(system.calls.len() as u8);
                            let mut noted_bytes = Vec::new();
                            for noted in system.calls.iter().take(NOTED_CALLS) {
                                extend_with_noted_call(&mut noted_bytes, noted);
                            }
                            noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
                            ported_results.extend(noted_bytes);
                        }
                    }
                }
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Matches `oracle/groups/window_system.c`.
const PAGE_BEFORE: i16 = 0x5a5a;

type PageRoutine = fn(&mut NotingSystem, &Screen, &mut EventWindow, i16);

const PAGE_ROUTINES: [(&str, PageRoutine); 2] =
    [("set_hpage", set_hpage), ("set_vpage", set_vpage)];

/// Scroll bars with no range, a range forwards and a range backwards, and pages shorter
/// than each range, as long, and longer.
///
/// Left out: ranges longer than 16 bits hold, which the oracle's wider `int` would not
/// wrap as the original's does.
#[test]
fn the_scroll_page_routines_match_the_original() {
    const RANGES: [(i16, i16); 5] = [(0, 0), (0, 10), (5, 4), (-10, 10), (100, -100)];
    const PAGES: [i16; 10] = [-201, -200, -1, 0, 1, 9, 10, 11, 20, 21];

    for (routine, ported_routine) in PAGE_ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for window in WINDOWS {
            for range in RANGES {
                for page in PAGES {
                    oracle_input.extend(window.to_le_bytes());
                    for number in [range.0, range.1, page] {
                        oracle_input.extend(number.to_le_bytes());
                    }

                    let mut system = NotingSystem {
                        calls: Vec::new(),
                        answer: 0,
                        letter_width: 0,
                        desktop: DESKTOPS[0],
                        pair: range,
                        music_time: None,
                        maximized: None,
                        window_size: None,
                        memory_locks: 0,
                        files: NotedFileCalls::default(),
                        cd_closings: 0,
                        memory_unlocks: 0,
                        picture_widths: None,
                        picture_heights: None,
                        made_ports_get_rows: false,
                        marks_cut_pictures: false,
                        disc: DiscPlayer::default(),
                        mouse_looks: None,
                        clicked_button: 0,
                        focus_object: None,
                    };
                    let screen = Screen {
                        window: WindowRef(window),
                        color_table: FarPointer::NONE,
                        disabled: 0,
                        ..Screen::default()
                    };
                    let mut paged_window = EventWindow {
                        horizontal_page: PAGE_BEFORE,
                        vertical_page: PAGE_BEFORE,
                        ..EventWindow::default()
                    };
                    ported_routine(&mut system, &screen, &mut paged_window, page);
                    ported_results.extend(paged_window.horizontal_page.to_le_bytes());
                    ported_results.extend(paged_window.vertical_page.to_le_bytes());
                    ported_results.push(system.calls.len() as u8);
                    let mut noted_bytes = Vec::new();
                    for noted in system.calls.iter().take(NOTED_CALLS) {
                        extend_with_noted_call(&mut noted_bytes, noted);
                    }
                    noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
                    ported_results.extend(noted_bytes);
                }
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Matches `oracle/groups/window_system.c`.
const BAR_PLACE_BEFORE: i16 = 0x1234;

/// Scroll bars with no range, a range forwards and a range backwards, and pages shorter
/// than each range, as long, and longer.
///
/// Left out: ranges longer than 16 bits hold, which the oracle's wider `int` would not
/// wrap as the original's does.
#[test]
fn set_bar_page_matches_the_original() {
    const HANDLES: [i16; 2] = [0x0456, -3];
    const RANGES: [(i16, i16); 5] = [(0, 0), (0, 10), (5, 4), (-10, 10), (100, -100)];
    const PAGES: [i16; 10] = [-201, -200, -1, 0, 1, 9, 10, 11, 20, 21];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for handle in HANDLES {
        for range in RANGES {
            for page in PAGES {
                for number in [handle, range.0, range.1, page] {
                    oracle_input.extend(number.to_le_bytes());
                }

                let mut system = NotingSystem {
                    calls: Vec::new(),
                    answer: 0,
                    letter_width: 0,
                    desktop: DESKTOPS[0],
                    pair: range,
                    music_time: None,
                    maximized: None,
                    window_size: None,
                    memory_locks: 0,
                    files: NotedFileCalls::default(),
                    cd_closings: 0,
                    memory_unlocks: 0,
                    picture_widths: None,
                    picture_heights: None,
                    made_ports_get_rows: false,
                    marks_cut_pictures: false,
                    disc: DiscPlayer::default(),
                    mouse_looks: None,
                    clicked_button: 0,
                    focus_object: None,
                };
                let control = Control {
                    system_window: handle,
                    ..Control::default()
                };
                let mut bar = ScrollBar {
                    page: PAGE_BEFORE,
                    place: BAR_PLACE_BEFORE,
                    ..ScrollBar::default()
                };
                set_bar_page(&mut system, &control, &mut bar, page);
                ported_results.extend(bar.page.to_le_bytes());
                ported_results.extend(bar.place.to_le_bytes());
                ported_results.push(system.calls.len() as u8);
                let mut noted_bytes = Vec::new();
                for noted in system.calls.iter().take(NOTED_CALLS) {
                    extend_with_noted_call(&mut noted_bytes, noted);
                }
                noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
                ported_results.extend(noted_bytes);
            }
        }
    }
    assert_matches_original("set_bar_page", &oracle_input, &ported_results);
}

/// What a closing routine changed in its screen: the number the screen shows, of two bytes.
const CHANGED_SCREEN_BYTES: i16 = 2;
/// Matches `oracle/groups/window_system.c`: the two bytes that hold what a screen shows
/// are both this beforehand.
const SHOWN_BEFORE: i16 = 0x5a5a;

/// Closes a screen and gives what it shows afterwards.
type ClosingRoutine = fn(&mut Game, &mut NotingSystem, &Screen) -> i16;

fn close_europe(game: &mut Game, system: &mut NotingSystem, _screen: &Screen) -> i16 {
    let mut europe_window = EuropeWindow {
        nation: SHOWN_BEFORE,
    };
    europe_win_done(game, system, &mut europe_window);
    europe_window.nation
}

fn close_colony(game: &mut Game, system: &mut NotingSystem, screen: &Screen) -> i16 {
    let mut colony_window = ColonyWindow {
        colony: SHOWN_BEFORE,
        panel: 0,
    };
    colony_win_done(game, system, &mut colony_window, screen);
    colony_window.colony
}

/// Each pair of windows for the main window and the screen, with Europe's screen open and
/// not. The original keeps whether Europe's screen is open as a number and the port as a
/// truth, so it is given as nought or one.
#[test]
fn the_closing_screens_match_the_original() {
    const ROUTINES: [(&str, ClosingRoutine); 2] = [
        ("EuropeWin_Done", close_europe),
        ("ColonyWin_Done", close_colony),
    ];

    for (routine, ported_routine) in ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for main_window in WINDOWS {
            for window in WINDOWS {
                for is_europe_open in [false, true] {
                    oracle_input.extend(main_window.to_le_bytes());
                    oracle_input.extend(window.to_le_bytes());
                    oracle_input.extend(i16::from(is_europe_open).to_le_bytes());

                    let mut game = Game::blank();
                    game.main_window.window = WindowRef(main_window);
                    game.is_europe_screen_open = is_europe_open;
                    let mut system = NotingSystem {
                        calls: Vec::new(),
                        answer: 0,
                        letter_width: 0,
                        desktop: DESKTOPS[0],
                        pair: (0, 0),
                        music_time: None,
                        maximized: None,
                        window_size: None,
                        memory_locks: 0,
                        files: NotedFileCalls::default(),
                        cd_closings: 0,
                        memory_unlocks: 0,
                        picture_widths: None,
                        picture_heights: None,
                        made_ports_get_rows: false,
                        marks_cut_pictures: false,
                        disc: DiscPlayer::default(),
                        mouse_looks: None,
                        clicked_button: 0,
                        focus_object: None,
                    };
                    let screen = Screen {
                        window: WindowRef(window),
                        color_table: FarPointer::NONE,
                        disabled: 0,
                        ..Screen::default()
                    };
                    let shown_afterwards = ported_routine(&mut game, &mut system, &screen);
                    ported_results.extend(CHANGED_SCREEN_BYTES.to_le_bytes());
                    ported_results.extend(shown_afterwards.to_le_bytes());
                    ported_results.extend(i16::from(game.is_europe_screen_open).to_le_bytes());
                    ported_results.push(system.calls.len() as u8);
                    let mut noted_bytes = Vec::new();
                    for noted in system.calls.iter().take(NOTED_CALLS) {
                        extend_with_noted_call(&mut noted_bytes, noted);
                    }
                    noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
                    ported_results.extend(noted_bytes);
                }
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Asks a screen to close; gives the routine's answer and what the screen shows afterwards.
type CloseRoutine = fn(&mut Game, &mut NotingSystem, &Screen) -> (i16, i16);

fn ask_europe_to_close(game: &mut Game, system: &mut NotingSystem, _: &Screen) -> (i16, i16) {
    let mut europe_window = EuropeWindow {
        nation: SHOWN_BEFORE,
    };
    let answer = europe_win_close(game, system, &mut europe_window);
    (answer, europe_window.nation)
}

fn ask_colony_to_close(game: &mut Game, system: &mut NotingSystem, screen: &Screen) -> (i16, i16) {
    let mut colony_window = ColonyWindow {
        colony: SHOWN_BEFORE,
        panel: 0,
    };
    let answer = colony_win_close(game, system, &mut colony_window, screen);
    (answer, colony_window.colony)
}

/// Each pair of windows for the main window and the screen, with Europe's screen open and
/// not, the screen being the window whose event is handled and not.
#[test]
fn the_screens_asked_to_close_match_the_original() {
    const ROUTINES: [(&str, CloseRoutine); 2] = [
        ("EuropeWin_Close", ask_europe_to_close),
        ("ColonyWin_Close", ask_colony_to_close),
    ];
    const THE_SCREEN: WindowRef = WindowRef(0x1048_0200);
    const NO_NUMBER: i16 = 0;

    for (routine, ported_routine) in ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for main_window in WINDOWS {
            for window in WINDOWS {
                for is_europe_open in [false, true] {
                    for is_event_handled in [false, true] {
                        oracle_input.extend(main_window.to_le_bytes());
                        oracle_input.extend(window.to_le_bytes());
                        oracle_input.extend(i16::from(is_europe_open).to_le_bytes());
                        oracle_input.extend(i16::from(is_event_handled).to_le_bytes());

                        let mut game = Game::blank();
                        game.main_window.window = WindowRef(main_window);
                        game.is_europe_screen_open = is_europe_open;
                        if is_event_handled {
                            game.event_window = THE_SCREEN;
                        }
                        let mut system = NotingSystem {
                            calls: Vec::new(),
                            answer: 0,
                            letter_width: 0,
                            desktop: DESKTOPS[0],
                            pair: (0, 0),
                            music_time: None,
                            maximized: None,
                            window_size: None,
                            memory_locks: 0,
                            files: NotedFileCalls::default(),
                            cd_closings: 0,
                            memory_unlocks: 0,
                            picture_widths: None,
                            picture_heights: None,
                            made_ports_get_rows: false,
                            marks_cut_pictures: false,
                            disc: DiscPlayer::default(),
                            mouse_looks: None,
                            clicked_button: 0,
                            focus_object: None,
                        };
                        let screen = Screen {
                            window: WindowRef(window),
                            color_table: FarPointer::NONE,
                            disabled: 0,
                            ..Screen::default()
                        };
                        let (answer, shown_afterwards) =
                            ported_routine(&mut game, &mut system, &screen);
                        let is_changed = shown_afterwards != SHOWN_BEFORE;
                        ported_results.extend(answer.to_le_bytes());
                        ported_results.extend(
                            if is_changed { CHANGED_SCREEN_BYTES } else { 0 }.to_le_bytes(),
                        );
                        ported_results.extend(
                            if is_changed {
                                shown_afterwards
                            } else {
                                NO_NUMBER
                            }
                            .to_le_bytes(),
                        );
                        ported_results.extend(i16::from(game.is_europe_screen_open).to_le_bytes());
                        ported_results.push(system.calls.len() as u8);
                        let mut noted_bytes = Vec::new();
                        for noted in system.calls.iter().take(NOTED_CALLS) {
                            extend_with_noted_call(&mut noted_bytes, noted);
                        }
                        noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
                        ported_results.extend(noted_bytes);
                    }
                }
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Widths and heights below the least, between the two, above the greatest and at each
/// bound; a least above the greatest, where the greatest wins; negative bounds and sizes.
/// The width's bounds differ from the height's, so a bound taken from the wrong pair shows.
#[test]
fn win_clamp_client_size_matches_the_original() {
    const BOUNDS: [([i16; 2], [i16; 2]); 4] = [
        ([100, 60], [640, 480]),
        ([0, 0], [0, 0]),
        ([300, 200], [250, 150]),
        ([-20, -10], [50, 40]),
    ];
    const SIZES: [i16; 9] = [-30, -20, 0, 60, 100, 250, 480, 640, 700];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for window in WINDOWS {
        for (least, greatest) in BOUNDS {
            for width in SIZES {
                for height in SIZES {
                    oracle_input.extend(window.to_le_bytes());
                    for number in [least[0], least[1], greatest[0], greatest[1], width, height] {
                        oracle_input.extend(number.to_le_bytes());
                    }

                    let mut system = NotingSystem {
                        calls: Vec::new(),
                        answer: 0,
                        letter_width: 0,
                        desktop: DESKTOPS[0],
                        pair: (0, 0),
                        music_time: None,
                        maximized: None,
                        window_size: None,
                        memory_locks: 0,
                        files: NotedFileCalls::default(),
                        cd_closings: 0,
                        memory_unlocks: 0,
                        picture_widths: None,
                        picture_heights: None,
                        made_ports_get_rows: false,
                        marks_cut_pictures: false,
                        disc: DiscPlayer::default(),
                        mouse_looks: None,
                        clicked_button: 0,
                        focus_object: None,
                    };
                    let screen = Screen {
                        window: WindowRef(window),
                        color_table: FarPointer::NONE,
                        disabled: 0,
                        ..Screen::default()
                    };
                    let event_window = EventWindow {
                        min_track_width: least[0],
                        min_track_height: least[1],
                        max_track_width: greatest[0],
                        max_track_height: greatest[1],
                        ..EventWindow::default()
                    };
                    win_clamp_client_size(&mut system, &screen, &event_window, width, height);
                    ported_results.push(system.calls.len() as u8);
                    let mut noted_bytes = Vec::new();
                    for noted in system.calls.iter().take(NOTED_CALLS) {
                        extend_with_noted_call(&mut noted_bytes, noted);
                    }
                    noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
                    ported_results.extend(noted_bytes);
                }
            }
        }
    }
    assert_matches_original("win_clamp_client_size", &oracle_input, &ported_results);
}

/// As for `win_clamp_client_size`, with insides that the frame's width and height take
/// below, between and above the bounds, and two handles for the title button.
///
/// Left out: insides within 0x2a of the greatest number 16 bits hold, whose sum with the
/// frame wraps in the original and not in the oracle's wider `int`.
#[test]
fn col_child_resize_cwin_matches_the_original() {
    const BOUNDS: [([i16; 2], [i16; 2]); 4] = [
        ([100, 60], [640, 480]),
        ([0, 0], [0, 0]),
        ([300, 200], [250, 150]),
        ([-20, -10], [50, 40]),
    ];
    const SIZES: [i16; 9] = [-50, -42, -20, 0, 58, 80, 230, 460, 700];
    const BUTTON_HANDLES: [i16; 2] = [0x0321, -7];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (variant, (least, greatest)) in BOUNDS.into_iter().enumerate() {
        for width in SIZES {
            for height in SIZES {
                let window = cycled(&WINDOWS, variant);
                let button_handle = cycled(&BUTTON_HANDLES, variant);
                oracle_input.extend(window.to_le_bytes());
                for number in [
                    least[0],
                    least[1],
                    greatest[0],
                    greatest[1],
                    width,
                    height,
                    button_handle,
                ] {
                    oracle_input.extend(number.to_le_bytes());
                }

                let mut system = NotingSystem {
                    calls: Vec::new(),
                    answer: 0,
                    letter_width: 0,
                    desktop: DESKTOPS[0],
                    pair: (0, 0),
                    music_time: None,
                    maximized: None,
                    window_size: None,
                    memory_locks: 0,
                    files: NotedFileCalls::default(),
                    cd_closings: 0,
                    memory_unlocks: 0,
                    picture_widths: None,
                    picture_heights: None,
                    made_ports_get_rows: false,
                    marks_cut_pictures: false,
                    disc: DiscPlayer::default(),
                    mouse_looks: None,
                    clicked_button: 0,
                    focus_object: None,
                };
                let screen = Screen {
                    window: WindowRef(window),
                    color_table: FarPointer::NONE,
                    disabled: 0,
                    ..Screen::default()
                };
                let event_window = EventWindow {
                    min_track_width: least[0],
                    min_track_height: least[1],
                    max_track_width: greatest[0],
                    max_track_height: greatest[1],
                    ..EventWindow::default()
                };
                let title_button = Control {
                    system_window: button_handle,
                    ..Control::default()
                };
                let mut child = ChildWindow::default();
                col_child_resize_cwin(
                    &mut system,
                    &screen,
                    &event_window,
                    &mut child,
                    &title_button,
                    width,
                    height,
                );
                extend_with_edges(&mut ported_results, child.rect);
                ported_results.push(system.calls.len() as u8);
                let mut noted_bytes = Vec::new();
                for noted in system.calls.iter().take(NOTED_CALLS) {
                    extend_with_noted_call(&mut noted_bytes, noted);
                }
                noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
                ported_results.extend(noted_bytes);
            }
        }
    }
    assert_matches_original("ColChild_ResizeCWin", &oracle_input, &ported_results);
}

/// Matches `oracle/groups/window_system.c`.
const PREFS_SALT: usize = 71;
const PREFS_BYTES: usize = 0x19c;
const PLACED_WINDOWS: usize = 3;
const UNPLACED_WINDOW: i16 = 0x7000;

fn number_at(bytes: &[u8], position: usize) -> i16 {
    i16::from_le_bytes([bytes[position], bytes[position + 1]])
}

/// The preferences as the oracle fills them with its pattern.
fn patterned_prefs() -> GamePrefs {
    const PLACEMENTS_AT: usize = 12;
    const PLACEMENT_BYTES: usize = 12;
    const SLOTS_AT: usize = PLACEMENTS_AT + MOST_PLACEMENTS * PLACEMENT_BYTES;

    let bytes: [u8; PREFS_BYTES] =
        std::array::from_fn(|position| pattern_byte(position, PREFS_SALT));
    GamePrefs {
        leading_number: i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        desktop_width: number_at(&bytes, 4),
        desktop_height: number_at(&bytes, 6),
        count: number_at(&bytes, 8),
        use_default_layout: number_at(&bytes, 10),
        placements: std::array::from_fn(|entry| {
            let at = PLACEMENTS_AT + entry * PLACEMENT_BYTES;
            Placement {
                window: number_at(&bytes, at),
                area: Rect {
                    left: number_at(&bytes, at + 2),
                    top: number_at(&bytes, at + 4),
                    right: number_at(&bytes, at + 6),
                    bottom: number_at(&bytes, at + 8),
                },
                state: number_at(&bytes, at + 10),
            }
        }),
        slots: std::array::from_fn(|slot| number_at(&bytes, SLOTS_AT + slot * 2)),
    }
}

fn extend_with_prefs(bytes: &mut Vec<u8>, prefs: &GamePrefs) {
    bytes.extend(prefs.leading_number.to_le_bytes());
    for number in [
        prefs.desktop_width,
        prefs.desktop_height,
        prefs.count,
        prefs.use_default_layout,
    ] {
        bytes.extend(number.to_le_bytes());
    }
    for placement in &prefs.placements {
        bytes.extend(placement.window.to_le_bytes());
        extend_with_edges(bytes, placement.area);
        bytes.extend(placement.state.to_le_bytes());
    }
    for slot in prefs.slots {
        bytes.extend(slot.to_le_bytes());
    }
}

fn extend_with_calls(bytes: &mut Vec<u8>, system: &NotingSystem) {
    bytes.push(system.calls.len() as u8);
    let mut noted_bytes = Vec::new();
    for noted in system.calls.iter().take(NOTED_CALLS) {
        extend_with_noted_call(&mut noted_bytes, noted);
    }
    noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
    bytes.extend(noted_bytes);
}

/// A window whose event is handled, as a placement case sets it up.
struct PlacedWindow {
    controls: Controls,
    screen: Screen,
    dialog: DialogWindow,
    child: ChildWindow,
}

const WINDOW_OF_THE_EVENT: WindowRef = WindowRef(0x0100_0000);

fn square(left: i16, top: i16, width: i16, height: i16) -> Rect {
    Rect {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

/// No placement in use, one, two, three and all of them; the window sought first, second
/// and third among those placed, placed twice and not placed; a child window that keeps
/// its placement, with either byte that says so, and one that does not; the window an
/// icon or not and maximized or not; a window narrower and lower than the desktop, as
/// wide and as high, wider only, higher only, both, as wide but lower, and as high but
/// narrower.
///
/// Left out: areas whose width or height passes 16 bits, which the oracle's wider `int`
/// would not wrap as the original's does.
fn assert_placement_handler_matches(
    routine: &str,
    handle_event: impl Fn(&mut Game, &mut NotingSystem, &PlacedWindow),
) {
    const COUNTS: [i16; 5] = [0, 1, 2, 3, MOST_PLACEMENTS as i16];
    const PLACED: [[i16; PLACED_WINDOWS]; 3] = [[5, 1, 5], [1, 5, 1], [9, 9, 1]];
    const KEPT_UNDER: [i16; 3] = [5, 1, 4];
    const KEPT_BYTES: [i8; 3] = [0, 1, -1];
    const DESKTOP: Rect = Rect {
        left: 0,
        top: 0,
        right: 640,
        bottom: 480,
    };

    let window_sizes = [
        square(20, 30, 600, 400),
        square(-4, -4, 640, 480),
        square(7, 9, 700, 400),
        square(7, 9, 600, 500),
        square(-30, -10, 700, 500),
        square(3, 5, 640, 400),
        square(3, 5, 600, 480),
    ];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut variant = 0;
    for count in COUNTS {
        for placed in PLACED {
            for kept_under in KEPT_UNDER {
                for is_kept in KEPT_BYTES {
                    for answers in 0..4i16 {
                        for window_size in window_sizes {
                            variant += 1;
                            let window = cycled(&WINDOWS, variant);
                            let keyboard_nav = (variant % 2) as i8;
                            let minimized = answers & 1;
                            let maximized = answers >> 1;
                            oracle_input.extend(window.to_le_bytes());
                            oracle_input.extend(count.to_le_bytes());
                            for number in placed {
                                oracle_input.extend(number.to_le_bytes());
                            }
                            oracle_input.extend(kept_under.to_le_bytes());
                            oracle_input.push(is_kept as u8);
                            oracle_input.push(keyboard_nav as u8);
                            oracle_input.extend(minimized.to_le_bytes());
                            oracle_input.extend(maximized.to_le_bytes());
                            extend_with_edges(&mut oracle_input, DESKTOP);
                            extend_with_edges(&mut oracle_input, window_size);

                            let mut game = Game::blank();
                            game.event_window = WINDOW_OF_THE_EVENT;
                            game.prefs = patterned_prefs();
                            game.prefs.count = count;
                            for (entry, placement) in game.prefs.placements.iter_mut().enumerate() {
                                placement.window = placed
                                    .get(entry)
                                    .copied()
                                    .unwrap_or(UNPLACED_WINDOW + entry as i16);
                            }
                            let mut controls = Controls::default();
                            controls
                                .keep_at(address_of_chained_control(Some(0)), Control::default());
                            let placed_window = PlacedWindow {
                                controls,
                                screen: Screen {
                                    window: WindowRef(window),
                                    color_table: FarPointer::NONE,
                                    disabled: 0,
                                    ..Screen::default()
                                },
                                dialog: DialogWindow {
                                    first_control: address_of_chained_control(Some(0)),
                                    keyboard_nav,
                                    ..DialogWindow::default()
                                },
                                child: ChildWindow {
                                    saves_placement: is_kept,
                                    placement_window: kept_under,
                                    ..ChildWindow::default()
                                },
                            };
                            let mut system = NotingSystem {
                                calls: Vec::new(),
                                answer: minimized as u32,
                                letter_width: 0,
                                desktop: DESKTOP,
                                pair: (0, 0),
                                music_time: None,
                                maximized: Some(maximized),
                                window_size: Some(window_size),
                                memory_locks: 0,
                                files: NotedFileCalls::default(),
                                cd_closings: 0,
                                memory_unlocks: 0,
                                picture_widths: None,
                                picture_heights: None,
                                made_ports_get_rows: false,
                                marks_cut_pictures: false,
                                disc: DiscPlayer::default(),
                                mouse_looks: None,
                                clicked_button: 0,
                                focus_object: None,
                            };
                            handle_event(&mut game, &mut system, &placed_window);
                            extend_with_prefs(&mut ported_results, &game.prefs);
                            extend_with_calls(&mut ported_results, &system);
                        }
                    }
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn col_child_min_button_matches_the_original() {
    assert_placement_handler_matches("ColChild_MinButton", |game, system, placed| {
        col_child_min_button(game, system, &placed.screen, &placed.child);
    });
}

#[test]
fn col_child_on_move_matches_the_original() {
    assert_placement_handler_matches("ColChild_OnMove", |game, system, placed| {
        col_child_on_move(
            game,
            system,
            &placed.controls,
            &placed.screen,
            &placed.dialog,
            &placed.child,
        );
    });
}

#[test]
fn main_win_on_move_matches_the_original() {
    assert_placement_handler_matches("MainWin_OnMove", |game, system, placed| {
        main_win_on_move(game, system, &placed.screen);
    });
}

#[test]
fn main_win_on_size_matches_the_original() {
    assert_placement_handler_matches("MainWin_OnSize", |game, system, placed| {
        main_win_on_size(game, system, &placed.screen);
    });
}

fn quiet_system() -> NotingSystem {
    NotingSystem {
        calls: Vec::new(),
        answer: 0,
        letter_width: 0,
        desktop: DESKTOPS[0],
        pair: (0, 0),
        music_time: None,
        maximized: None,
        window_size: None,
        memory_locks: 0,
        files: NotedFileCalls::default(),
        cd_closings: 0,
        memory_unlocks: 0,
        picture_widths: None,
        picture_heights: None,
        made_ports_get_rows: false,
        marks_cut_pictures: false,
        disc: DiscPlayer::default(),
        mouse_looks: None,
        clicked_button: 0,
        focus_object: None,
    }
}

#[test]
#[should_panic(expected = "ColChild_MinButton reads the window whose event is handled")]
fn col_child_min_button_refuses_to_run_with_no_event_handled() {
    col_child_min_button(
        &mut Game::blank(),
        &mut quiet_system(),
        &Screen::default(),
        &ChildWindow::default(),
    );
}

#[test]
#[should_panic(expected = "ColChild_OnMove reads the window whose event is handled")]
fn col_child_on_move_refuses_to_run_with_no_event_handled() {
    col_child_on_move(
        &mut Game::blank(),
        &mut quiet_system(),
        &Controls::default(),
        &Screen::default(),
        &DialogWindow::default(),
        &ChildWindow::default(),
    );
}

fn game_placing_the_main_window() -> Game {
    let mut game = Game::blank();
    game.prefs.count = 1;
    game.prefs.placements[0].window = 1;
    game
}

#[test]
#[should_panic(expected = "MainWin_OnMove reads the window whose event is handled")]
fn main_win_on_move_refuses_to_run_with_no_event_handled() {
    main_win_on_move(
        &mut game_placing_the_main_window(),
        &mut quiet_system(),
        &Screen::default(),
    );
}

#[test]
#[should_panic(expected = "MainWin_OnSize reads the window whose event is handled")]
fn main_win_on_size_refuses_to_run_with_no_event_handled() {
    main_win_on_size(
        &mut game_placing_the_main_window(),
        &mut quiet_system(),
        &Screen::default(),
    );
}

/// Each desktop the system cases use, one that starts away from the corner and one whose
/// right and bottom edges are before its left and top. Nothing is left out: the width and
/// the height are kept in 16 bits in the original and in the oracle alike.
#[test]
fn game_prefs_default_matches_the_original() {
    let mut desktops = DESKTOPS.to_vec();
    desktops.push(square(-100, 50, 800, 600));
    desktops.push(Rect {
        left: 300,
        top: 200,
        right: 100,
        bottom: 50,
    });
    desktops.push(Rect {
        left: i16::MIN,
        top: i16::MAX,
        right: i16::MAX,
        bottom: i16::MIN,
    });

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for desktop in desktops {
        extend_with_edges(&mut oracle_input, desktop);
        let mut system = quiet_system();
        system.desktop = desktop;
        let mut prefs = patterned_prefs();
        game_prefs_default(&mut system, &mut prefs);
        extend_with_prefs(&mut ported_results, &prefs);
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original("GamePrefs_Default", &oracle_input, &ported_results);
}

/// For the loader and the constructor that loads. Answers for the calls on files: a file
/// that does not open, files that open and are
/// not as long as the preferences, one that is just that long once the answer is cut to
/// the 16 bits the opening is answered with, and one that is just that long. Each with
/// the desktop the bytes read were saved on, desktops that differ from it in width alone
/// and in height alone, and a usual desktop.
#[test]
fn game_prefs_load_prefs_matches_the_original() {
    const FILE_ANSWERS: [i32; 5] = [0, 1, -1, 0x0001_019c, PREFS_BYTES as i32];
    let saved_width = i16::from_le_bytes([FIRST_BYTE_READ + 4, FIRST_BYTE_READ + 5]);
    let saved_height = i16::from_le_bytes([FIRST_BYTE_READ + 6, FIRST_BYTE_READ + 7]);
    let desktops = [
        square(0, 0, saved_width, saved_height),
        square(10, 0, saved_width, saved_height.wrapping_add(1)),
        square(0, 10, saved_width.wrapping_add(1), saved_height),
        DESKTOPS[0],
    ];

    type Loader = fn(&mut NotingSystem, &mut GamePrefs);
    const LOADERS: [(&str, Loader); 2] = [
        ("GamePrefs_LoadPrefs", game_prefs_load_prefs),
        ("GamePrefs_ctor", game_prefs_ctor),
    ];

    for (routine, load) in LOADERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for file_answer in FILE_ANSWERS {
            for desktop in desktops {
                oracle_input.extend(file_answer.to_le_bytes());
                extend_with_edges(&mut oracle_input, desktop);
                let mut system = quiet_system();
                system.desktop = desktop;
                system.files.answer = file_answer;
                let mut prefs = patterned_prefs();
                load(&mut system, &mut prefs);
                extend_with_prefs(&mut ported_results, &prefs);
                system.files.extend_with_noted(&mut ported_results);
                extend_with_calls(&mut ported_results, &system);
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// For the saver and the destructor that saves. Answers for the calls on files: nought,
/// one, all bits set and one that is not nought only past 16 bits. The file is written and closed whatever the system answers.
#[test]
fn game_prefs_save_prefs_matches_the_original() {
    const FILE_ANSWERS: [i32; 4] = [0, 1, -1, 0x0001_0000];

    type Saver = fn(&mut NotingSystem, &mut GamePrefs);
    const SAVERS: [(&str, Saver); 2] = [
        ("GamePrefs_SavePrefs", game_prefs_save_prefs),
        ("GamePrefs_dtor", game_prefs_dtor),
    ];

    for (routine, save) in SAVERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for file_answer in FILE_ANSWERS {
            oracle_input.extend(file_answer.to_le_bytes());
            extend_with_edges(&mut oracle_input, DESKTOPS[0]);
            let mut system = quiet_system();
            system.files.answer = file_answer;
            let mut prefs = patterned_prefs();
            save(&mut system, &mut prefs);
            extend_with_prefs(&mut ported_results, &prefs);
            system.files.extend_with_noted(&mut ported_results);
            extend_with_calls(&mut ported_results, &system);
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// The oracle notes only the first bytes the preferences are saved in; the rest are those
/// the loader reads back, whose layout its check compares with the original.
#[test]
fn saved_prefs_are_read_back_as_they_were() {
    let prefs = patterned_prefs();
    assert_eq!(GamePrefs::from_bytes(&prefs.to_bytes()), prefs);
}

const RESIZE_AREAS: [[i16; 4]; 6] = [
    [0, 0, 640, 480],
    [10, 20, 310, 220],
    [5, 5, 5, 5],
    [300, 200, 100, 50],
    [-0x3000, -0x2000, 0x4000, 0x5000],
    [7, 0, 7, 90],
];
/// What the system may answer for a port made anew: 1 that it was made, 0 that it was
/// not, and numbers the original tells from 1 although no system gives them.
const INIT_ANSWERS: [i16; 5] = [1, 0, 2, -1, 0x101];

fn assert_resize_port_matches(
    routine: &str,
    areas: &[Option<Rect>],
    ported_routine: impl Fn(&mut NotingSystem, &mut Port, &Screen, Option<&Rect>) -> i16,
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (variant, area) in areas.iter().enumerate() {
        for answer in INIT_ANSWERS {
            let window = cycled(&WINDOWS, variant);
            let surface = cycled(&WINDOWS, variant + 1);
            let edges = area.map_or([0; 4], |area| {
                [area.left, area.top, area.right, area.bottom]
            });
            oracle_input.extend(window.to_le_bytes());
            oracle_input.extend(surface.to_le_bytes());
            oracle_input.extend(i16::from(area.is_some()).to_le_bytes());
            for number in edges.into_iter().chain([answer]) {
                oracle_input.extend(number.to_le_bytes());
            }

            let mut system = noting_system(u32::from(answer as u16));
            let screen = Screen {
                window: WindowRef(window),
                color_table: FarPointer::NONE,
                disabled: 0,
                ..Screen::default()
            };
            let mut port = Port {
                window: WindowRef(surface),
                ..Port::default()
            };
            let port_before = port;
            let given = ported_routine(&mut system, &mut port, &screen, area.as_ref());
            let changed_bytes = i16::from(port != port_before);
            ported_results.extend(given.to_le_bytes());
            ported_results.extend(changed_bytes.to_le_bytes());
            extend_with_calls(&mut ported_results, &system);
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

fn resize_areas() -> Vec<Option<Rect>> {
    RESIZE_AREAS
        .into_iter()
        .map(|[left, top, right, bottom]| {
            Some(Rect {
                left,
                top,
                right,
                bottom,
            })
        })
        .collect()
}

/// Areas with and without width and height, and one turned inside out, with each answer
/// of the system: the inside of the window is resized only when the answer is 1.
///
/// Left out: no area, which the original reads the width and height of all the same, and
/// areas whose width or height does not fit 16 bits.
#[test]
fn game_win_resize_port_matches_the_original() {
    assert_resize_port_matches(
        "GameWin_ResizePort",
        &resize_areas(),
        |system, port, screen, area| {
            game_win_resize_port(system, port, screen, area.expect("every case has an area"))
        },
    );
}

/// As for `GameWin_ResizePort`, and with no area. The answer is the system's, whatever
/// it is.
#[test]
fn grport_resize_port_matches_the_original() {
    let mut areas = resize_areas();
    areas.push(None);
    assert_resize_port_matches("GRPort_ResizePort", &areas, |system, port, _, area| {
        grport_resize_port(system, port, area)
    });
}

/// An encyclopedia that is modal, with flags of one and of more than one bit, and one
/// that is not, with each answer of the system for a port made anew, and a modal window
/// beforehand that is the encyclopedia's, another, and none.
fn assert_pedia_close_matches(
    routine: &str,
    is_event_handled: bool,
    close: impl Fn(&mut Game, &mut NotingSystem, PediaWindowParts),
) {
    /// Matches `oracle/groups/window_system.c`.
    const UNTOUCHED_BYTE: i8 = 0x5a;
    const UNTOUCHED: i16 = 0x5a5a;
    const OTHER_BYTES_CHANGED: i16 = 0;
    const MODAL_FLAGS: [i8; 4] = [0, 1, -128, 0x40];
    const MAIN_WINDOW: u32 = 0x1050_05ca;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (variant, modal) in MODAL_FLAGS.into_iter().enumerate() {
        for answer in INIT_ANSWERS {
            for modal_window in [0, 0x1060_4444, WINDOWS[0]] {
                let window = cycled(&WINDOWS, variant);
                let surface = cycled(&WINDOWS, variant + 1);
                let list_surface = cycled(&WINDOWS, variant + 2);
                let main_window = MAIN_WINDOW;
                for reference in [window, surface, list_surface, main_window, modal_window] {
                    oracle_input.extend(reference.to_le_bytes());
                }
                oracle_input.extend(modal.to_le_bytes());
                oracle_input.extend(answer.to_le_bytes());
                oracle_input.push(u8::from(is_event_handled));

                let mut system = noting_system(u32::from(answer as u16));
                let mut game = Game::blank();
                if is_event_handled {
                    game.event_window = EVENT_WINDOW;
                }
                game.main_window.window = WindowRef(main_window);
                game.modal_window = WindowRef(modal_window);
                let screen = Screen {
                    window: WindowRef(window),
                    color_table: FarPointer::NONE,
                    disabled: 0,
                    ..Screen::default()
                };
                let mut pedia = PediaWindow {
                    kind: UNTOUCHED,
                    category: UNTOUCHED,
                    scroll_bar_made: UNTOUCHED_BYTE,
                    modal,
                    initialised: UNTOUCHED_BYTE,
                };
                let mut event_window = EventWindow {
                    running: UNTOUCHED,
                    ..EventWindow::default()
                };
                let event_window_before = event_window;
                let mut window_port = Port {
                    window: WindowRef(surface),
                    ..Port::default()
                };
                let mut list_port = Port {
                    window: WindowRef(list_surface),
                    ..Port::default()
                };
                let ports_before = (window_port, list_port);
                close(
                    &mut game,
                    &mut system,
                    PediaWindowParts {
                        window: &mut pedia,
                        screen: &screen,
                        event_window: &mut event_window,
                        window_port: &mut window_port,
                        list_port: &mut list_port,
                    },
                );
                assert_eq!(pedia.kind, UNTOUCHED);
                assert_eq!((window_port, list_port), ports_before);
                assert_eq!(
                    event_window,
                    EventWindow {
                        running: event_window.running,
                        ..event_window_before
                    }
                );
                ported_results.extend(pedia.category.to_le_bytes());
                ported_results.extend(pedia.modal.to_le_bytes());
                ported_results.extend(pedia.initialised.to_le_bytes());
                ported_results.extend(event_window.running.to_le_bytes());
                ported_results.extend(game.modal_window.0.to_le_bytes());
                ported_results.extend(OTHER_BYTES_CHANGED.to_le_bytes());
                extend_with_calls(&mut ported_results, &system);
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Where the original keeps the window whose event is handled; any address but nought
/// does.
const EVENT_WINDOW: WindowRef = WindowRef(0x1060_0026);

#[test]
fn pedia_win_done_matches_the_original() {
    assert_pedia_close_matches("PediaWin_Done", false, pedia_win_done);
}

/// As for `PediaWin_Done`, with the encyclopedia the window whose event is handled, and
/// with no such window, for which nothing happens.
#[test]
fn pedia_win_on_okclick_matches_the_original() {
    for is_event_handled in [true, false] {
        assert_pedia_close_matches("PediaWin_OnOKClick", is_event_handled, pedia_win_on_okclick);
    }
}

/// What a case of a game window gives: its window, the surface of its drawing port and
/// what the system answers.
fn game_window_cases() -> Vec<(u32, u32, u32)> {
    const ANSWERS: [u32; 4] = [0, 1, 0x1060_0c00, 0xffff_0002];

    let mut cases = Vec::new();
    for (variant, window) in WINDOWS.into_iter().enumerate() {
        for answer in ANSWERS {
            cases.push((window, cycled(&WINDOWS, variant + 1), answer));
        }
    }
    cases
}

type WindowReleaser = fn(&mut NotingSystem, &mut Port, &mut Screen);

const WINDOW_RELEASERS: [(&str, WindowReleaser); 7] = [
    ("win_release_1010_eb42", win_release_1010_eb42),
    ("win_release_1020_ac61", win_release_1020_ac61),
    ("win_release_1040_acac", win_release_1040_acac),
    ("win_release_1048_e0a1", win_release_1048_e0a1),
    ("win_release_1050_9148", win_release_1050_9148),
    ("win_release_1058_bca9", win_release_1058_bca9),
    ("win_release_1060_659e", win_release_1060_659e),
];

const OTHER_BYTES_CHANGED: i16 = 0;

/// Each window and surface with answers of the system that are nought, small, a window
/// and a number of more than 16 bits: the window is what the system answers for
/// disposing of it, and the port is left as it is.
#[test]
fn each_game_window_is_released_as_in_the_original() {
    for (routine, release) in WINDOW_RELEASERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for (window, surface, answer) in game_window_cases() {
            for number in [window, surface, answer] {
                oracle_input.extend(number.to_le_bytes());
            }
            let mut system = noting_system(answer);
            let mut screen = Screen {
                window: WindowRef(window),
                color_table: FarPointer::NONE,
                disabled: 0,
                ..Screen::default()
            };
            let screen_before = screen;
            let mut port = Port {
                window: WindowRef(surface),
                ..Port::default()
            };
            let port_before = port;
            release(&mut system, &mut port, &mut screen);
            assert_eq!(port, port_before);
            assert_eq!(
                screen,
                Screen {
                    window: screen.window,
                    ..screen_before
                }
            );
            ported_results.extend(screen.window.0.to_le_bytes());
            ported_results.extend(OTHER_BYTES_CHANGED.to_le_bytes());
            extend_with_calls(&mut ported_results, &system);
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Matches `oracle/groups/window_system.c`.
const WINDOW_COLORS: FarPointer = FarPointer(0x1060_3500);
/// Where the original keeps the window object that is resized; any address does.
const RESIZED_WINDOW: WindowRef = WindowRef(0x1060_3600);

/// Each game window with a port that is as wide and as high as asked, that differs in
/// width alone, in height alone and in both, with and without a routine to lay itself
/// out. The system's answers include 1, for which alone the inside of the window is
/// resized. The port is left as it is, as the stand-in for the system leaves it.
///
/// Left out: a window object that is not a game window, which the original would resize
/// as its own class does.
#[test]
fn game_win_resize_matches_the_original() {
    const PORT_SIZE: (i16, i16) = (320, 200);
    const SIZES_ASKED: [(i16, i16); 6] = [
        (320, 200),
        (321, 200),
        (320, 199),
        (640, 480),
        (0, 0),
        (-1, i16::MAX),
    ];
    /// The oracle's port is of untouched bytes beside what a case sets.
    const BOUNDS_OF_UNTOUCHED_BYTES: Rect = Rect {
        left: 0x5a5a,
        top: 0x5a5a,
        right: 0x5a5a,
        bottom: 0x5a5a,
    };
    const HAS_NO_EVENT_WINDOW: i16 = 0;
    const IS_THE_EVENT_WINDOW: i16 = 1;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (window, surface, answer) in game_window_cases() {
        for (width, height) in SIZES_ASKED {
            for has_relayout in [true, false] {
                for number in [window, surface, answer] {
                    oracle_input.extend(number.to_le_bytes());
                }
                for number in [
                    PORT_SIZE.0,
                    PORT_SIZE.1,
                    width,
                    height,
                    i16::from(has_relayout),
                ] {
                    oracle_input.extend(number.to_le_bytes());
                }
                let mut game = Game::blank();
                let mut system = noting_system(answer);
                let screen = Screen {
                    window: WindowRef(window),
                    color_table: WINDOW_COLORS,
                    disabled: 0,
                    ..Screen::default()
                };
                let mut port = Port {
                    width: PORT_SIZE.0,
                    height: PORT_SIZE.1,
                    bounds: BOUNDS_OF_UNTOUCHED_BYTES,
                    window: WindowRef(surface),
                    ..Port::default()
                };
                let port_before = port;
                let game_window = GameWindow {
                    relayout: if has_relayout {
                        RELAYOUT_HANDLER
                    } else {
                        Handler::NONE
                    },
                };
                game_win_resize(
                    &mut game,
                    &mut system,
                    RESIZED_WINDOW,
                    &game_window,
                    &mut port,
                    &screen,
                    width,
                    height,
                );
                assert_eq!(port, port_before);
                let event_window_fact = if game.event_window == RESIZED_WINDOW {
                    IS_THE_EVENT_WINDOW
                } else {
                    assert_eq!(game.event_window, WindowRef::NONE);
                    HAS_NO_EVENT_WINDOW
                };
                ported_results.extend(event_window_fact.to_le_bytes());
                ported_results.extend(screen.window.0.to_le_bytes());
                ported_results.extend(OTHER_BYTES_CHANGED.to_le_bytes());
                extend_with_calls(&mut ported_results, &system);
            }
        }
    }
    assert_matches_original("GameWin_Resize", &oracle_input, &ported_results);
}

/// As for the routines that release a game window: the backdrop is hidden, its port is
/// made anew, its inside resized only when the system answers 1 for the port, and it
/// shows neither half afterwards.
#[test]
fn win_hide_1050_6e73_matches_the_original() {
    const SHOWN_HALF_BEFORE: i16 = 0x0102;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (window, surface, answer) in game_window_cases() {
        for number in [window, surface, answer] {
            oracle_input.extend(number.to_le_bytes());
        }
        let mut system = noting_system(answer);
        let screen = Screen {
            window: WindowRef(window),
            color_table: FarPointer::NONE,
            disabled: 0,
            ..Screen::default()
        };
        let mut port = Port {
            window: WindowRef(surface),
            ..Port::default()
        };
        let port_before = port;
        let mut backdrop = BackdropWindow {
            shown_half: SHOWN_HALF_BEFORE,
        };
        win_hide_1050_6e73(&mut system, &mut backdrop, &mut port, &screen);
        assert_eq!(port, port_before);
        ported_results.extend(backdrop.shown_half.to_le_bytes());
        ported_results.extend(screen.window.0.to_le_bytes());
        ported_results.extend(OTHER_BYTES_CHANGED.to_le_bytes());
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original("win_hide_1050_6e73", &oracle_input, &ported_results);
}

/// As for `win_hide_1050_6e73`, with the backdrop's event being handled and not.
#[test]
fn hide_owner_window_matches_the_original() {
    const SHOWN_HALF_BEFORE: i16 = 0x0102;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (window, surface, answer) in game_window_cases() {
        for is_event_handled in [true, false] {
            for number in [window, surface, answer] {
                oracle_input.extend(number.to_le_bytes());
            }
            oracle_input.push(u8::from(is_event_handled));
            let mut game = Game::blank();
            game.event_window = if is_event_handled {
                EVENT_WINDOW
            } else {
                WindowRef::NONE
            };
            let mut system = noting_system(answer);
            let screen = Screen {
                window: WindowRef(window),
                color_table: FarPointer::NONE,
                disabled: 0,
                ..Screen::default()
            };
            let mut port = Port {
                window: WindowRef(surface),
                ..Port::default()
            };
            let mut backdrop = BackdropWindow {
                shown_half: SHOWN_HALF_BEFORE,
            };
            let given_back =
                hide_owner_window(&game, &mut system, &mut backdrop, &mut port, &screen);
            ported_results.extend(given_back.to_le_bytes());
            ported_results.extend(backdrop.shown_half.to_le_bytes());
            ported_results.extend(screen.window.0.to_le_bytes());
            ported_results.extend(OTHER_BYTES_CHANGED.to_le_bytes());
            extend_with_calls(&mut ported_results, &system);
        }
    }
    assert_matches_original("hide_owner_window", &oracle_input, &ported_results);
}

fn noting_system(answer: u32) -> NotingSystem {
    NotingSystem {
        calls: Vec::new(),
        answer,
        letter_width: 0,
        desktop: DESKTOPS[0],
        pair: (0, 0),
        music_time: None,
        maximized: None,
        window_size: None,
        memory_locks: 0,
        files: NotedFileCalls::default(),
        cd_closings: 0,
        memory_unlocks: 0,
        picture_widths: None,
        picture_heights: None,
        made_ports_get_rows: false,
        marks_cut_pictures: false,
        disc: DiscPlayer::default(),
        mouse_looks: None,
        clicked_button: 0,
        focus_object: None,
    }
}

/// Handles at the ends of what 16 bits hold and between. The text is the system's, the
/// same for every control.
#[test]
fn ctl_get_text_matches_the_original() {
    const TEXT_BUFFER_BYTES: usize = 16;
    const UNTOUCHED_BYTE: u8 = 0x5a;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for handle in [0, 1, 0x0432, -1, i16::MIN, i16::MAX] {
        oracle_input.extend(handle.to_le_bytes());
        let mut system = noting_system(0);
        let control = Control {
            system_window: handle,
            ..Control::default()
        };
        let mut text = [UNTOUCHED_BYTE; TEXT_BUFFER_BYTES];
        ctl_get_text(&mut system, &control, &mut text);
        ported_results.extend(text);
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original("ctl_get_text", &oracle_input, &ported_results);
}

/// Each of the popup's three boxes asked for, the boxes' handles at the ends of what 16 bits
/// hold and between. The text is the system's, the same for every box.
#[test]
fn popup_get_edit_text_matches_the_original() {
    const TEXT_BUFFER_BYTES: usize = 16;
    const UNTOUCHED_BYTE: u8 = 0x5a;
    const HANDLES: [[i16; 3]; 3] = [
        [0x0432, 0x0433, 0x0434],
        [0, i16::MIN, i16::MAX],
        [-1, 1, 0x2a1],
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for handles in HANDLES {
        for edit_box in 0..handles.len() as i16 {
            for number in handles.iter().chain([&edit_box]) {
                oracle_input.extend(number.to_le_bytes());
            }
            let (controls, popup) = popup_with_edit_boxes(&handles);
            let mut system = noting_system(0);
            let mut text = [UNTOUCHED_BYTE; TEXT_BUFFER_BYTES];
            popup_get_edit_text(&mut system, &controls, &popup, edit_box, &mut text);
            ported_results.extend(text);
            extend_with_calls(&mut ported_results, &system);
        }
    }
    assert_matches_original("popup_get_edit_text", &oracle_input, &ported_results);
}

/// The same boxes as for `popup_get_edit_text`.
#[test]
fn popup_get_first_edit_text_matches_the_original() {
    const TEXT_BUFFER_BYTES: usize = 16;
    const UNTOUCHED_BYTE: u8 = 0x5a;
    const HANDLES: [[i16; 3]; 3] = [
        [0x0432, 0x0433, 0x0434],
        [0, i16::MIN, i16::MAX],
        [-1, 1, 0x2a1],
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for handles in HANDLES {
        for handle in handles {
            oracle_input.extend(handle.to_le_bytes());
        }
        let (controls, popup) = popup_with_edit_boxes(&handles);
        let mut system = noting_system(0);
        let mut text = [UNTOUCHED_BYTE; TEXT_BUFFER_BYTES];
        popup_get_first_edit_text(&mut system, &controls, &popup, &mut text);
        ported_results.extend(text);
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original("popup_get_first_edit_text", &oracle_input, &ported_results);
}

/// A popup with an edit box for each handle, and the controls that hold them.
fn popup_with_edit_boxes(handles: &[i16]) -> (Controls, Popup) {
    let mut controls = Controls::default();
    let edit_boxes = controls.make_controls(handles.len(), sedit_box_ctor_1050_89e7);
    for (index, &handle) in handles.iter().enumerate() {
        controls.change_at(edit_boxes.address_of(index), "the check", |control| {
            control.system_window = handle;
        });
    }
    let popup = Popup {
        edit_boxes: Some(edit_boxes),
        ..Popup::default()
    };
    (controls, popup)
}

#[test]
#[should_panic(expected = "popup_get_edit_text asks for box 3 of the 3 the popup has")]
fn a_box_past_the_popups_boxes_is_refused() {
    let (controls, popup) = popup_with_edit_boxes(&[1, 2, 3]);
    popup_get_edit_text(&mut noting_system(0), &controls, &popup, 3, &mut [0; 16]);
}

#[test]
#[should_panic(expected = "popup_get_edit_text asks for box -1 of the 0 the popup has")]
fn a_box_before_the_popups_boxes_is_refused() {
    let controls = Controls::default();
    popup_get_edit_text(
        &mut noting_system(0),
        &controls,
        &Popup::default(),
        -1,
        &mut [0; 16],
    );
}

/// Handles at the ends of what 16 bits hold and between. The text is the system's, the
/// same for every line.
#[test]
fn ctl_sel_text_matches_the_original() {
    const TEXT_BUFFER_BYTES: usize = 16;
    const UNTOUCHED_BYTE: u8 = 0x5a;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for handle in [0, 1, 0x0432, -1, i16::MIN, i16::MAX] {
        oracle_input.extend(handle.to_le_bytes());
        let mut system = noting_system(0);
        let control = Control {
            system_window: handle,
            ..Control::default()
        };
        let mut text = [UNTOUCHED_BYTE; TEXT_BUFFER_BYTES];
        ctl_sel_text(&mut system, &control, &mut text);
        ported_results.extend(text);
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original("ctl_sel_text", &oracle_input, &ported_results);
}

/// Handles and lines at the ends of what 16 bits hold and between.
#[test]
fn listbox_get_text_1050_8d5d_matches_the_original() {
    const TEXT_BUFFER_BYTES: usize = 16;
    const UNTOUCHED_BYTE: u8 = 0x5a;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for handle in [0, 1, 0x0432, -1, i16::MIN, i16::MAX] {
        for line in [0i16, 3, -1, i16::MAX] {
            oracle_input.extend(handle.to_le_bytes());
            oracle_input.extend(line.to_le_bytes());
            let mut system = noting_system(0);
            let control = Control {
                system_window: handle,
                ..Control::default()
            };
            let mut text = [UNTOUCHED_BYTE; TEXT_BUFFER_BYTES];
            listbox_get_text_1050_8d5d(&mut system, &control, line, &mut text);
            ported_results.extend(text);
            extend_with_calls(&mut ported_results, &system);
        }
    }
    assert_matches_original("listbox_get_text_1050_8d5d", &oracle_input, &ported_results);
}

/// Handles, counts that include the greatest 16 bits hold, which the original's count
/// passes into the least, and texts of no letters, of some and of as many as are
/// compared.
#[test]
fn obj_forward_and_count_matches_the_original() {
    const TEXTS: [&[u8]; 3] = [b"Boston", b"", b"Fifteen letters"];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for handle in [0i16, 0x0432, -1] {
        for count in [0i16, 1, -1, i16::MAX, i16::MIN] {
            for text in TEXTS {
                oracle_input.extend(handle.to_le_bytes());
                oracle_input.extend(count.to_le_bytes());
                let mut text_given = [0; TITLE_BYTES];
                text_given[..text.len()].copy_from_slice(text);
                oracle_input.extend(text_given);
                let mut system = noting_system(0);
                let control = Control {
                    system_window: handle,
                    ..Control::default()
                };
                let mut list_box = ListBox {
                    count,
                    ..ListBox::default()
                };
                obj_forward_and_count(&mut system, &control, &mut list_box, text);
                ported_results.extend(list_box.count.to_le_bytes());
                extend_with_calls(&mut ported_results, &system);
            }
        }
    }
    assert_matches_original("obj_forward_and_count", &oracle_input, &ported_results);
}

/// Matches `oracle/groups/window_system.c`: where the window object `Screen_Init` is given
/// is kept.
const INITIALISED_SCREEN_AT: WindowRef = WindowRef(0x1060_a4d4);

/// What a routine that makes a window object's window is given besides the system.
struct WindowBuilding<'a> {
    screen: &'a mut Screen,
    table: &'a mut EventTable,
    events: &'a mut EventWindow,
    making: &'a WindowMaking<'a>,
    colors: &'a ColorTable,
    owner: &'a Screen,
}

/// Matches `oracle/groups/window_system.c`: where the table of colours given is kept.
const BUILDING_COLORS_AT: FarPointer = FarPointer(0x1060_5000);

/// Each window, among them none, with styles, titles, places and palettes at the ends of
/// what 16 bits hold and between, windows made that are and are not none, and owners with
/// and without a window.
fn assert_window_building_matches(routine: &str, build: fn(&mut NotingSystem, WindowBuilding)) {
    assert_window_building_reports(routine, build, Reported::Screen);
}

/// Which parts of the window object a routine that makes its window is checked on.
#[derive(PartialEq)]
enum Reported {
    Screen,
    ScreenAndEventTable,
    ScreenEventTableAndMenu,
}

fn assert_window_building_reports(
    routine: &str,
    build: impl Fn(&mut NotingSystem, WindowBuilding),
    reported: Reported,
) {
    const OTHER_BYTES_CHANGED: i16 = 0;
    const UNTOUCHED_BYTE: u8 = 0x5a;
    const UNTOUCHED_HANDLER: Handler = Handler(0x5a5a_5a5a);
    const PLACES: [ScreenBox; 3] = [
        ScreenBox {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
        },
        ScreenBox {
            x: -1,
            y: -1,
            width: -1,
            height: -1,
        },
        ScreenBox {
            x: i16::MIN,
            y: 17,
            width: i16::MAX,
            height: 0,
        },
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut variant = 0;
    for window in WINDOWS {
        for style in NUMBERS {
            for title in TITLES {
                variant += 1;
                let place = cycled(&PLACES, variant);
                let palette = cycled(&[0u16, 0x0b21, 0xffff], variant + 1);
                let window_made = cycled(&ANSWERS, variant + 2);
                let owner_window = cycled(&WINDOWS, variant + 1);
                let mut title_bytes = [0u8; TITLE_BYTES];
                title_bytes[..title.len()].copy_from_slice(title);
                oracle_input.extend(window.to_le_bytes());
                oracle_input.extend(style.to_le_bytes());
                oracle_input.extend(title_bytes);
                for number in [place.x, place.y, place.width, place.height] {
                    oracle_input.extend(number.to_le_bytes());
                }
                oracle_input.extend(palette.to_le_bytes());
                oracle_input.extend(window_made.to_le_bytes());
                oracle_input.extend(owner_window.to_le_bytes());

                let mut system = noting_system(window_made);
                let mut screen = Screen {
                    style: 0x5a5a,
                    window: WindowRef(window),
                    color_table: FarPointer(0x5a5a_5a5a),
                    disabled: 0x5a,
                    unread_word: 0x5a5a,
                };
                let screen_before = screen;
                let owner = Screen {
                    window: WindowRef(owner_window),
                    ..screen_before
                };
                let mut table = EventTable {
                    handlers: [UNTOUCHED_HANDLER; EVENT_COUNT],
                };
                let mut events = DialogWindowParts::all_bytes(UNTOUCHED_BYTE).events;
                let events_before = events;
                build(
                    &mut system,
                    WindowBuilding {
                        screen: &mut screen,
                        table: &mut table,
                        events: &mut events,
                        making: &WindowMaking {
                            title,
                            style,
                            place,
                        },
                        colors: &colors_of_palette(palette),
                        owner: &owner,
                    },
                );
                assert_eq!(
                    screen,
                    Screen {
                        style: screen.style,
                        window: screen.window,
                        color_table: screen.color_table,
                        ..screen_before
                    }
                );
                let table_kept = if screen.color_table == BUILDING_COLORS_AT {
                    0
                } else {
                    screen.color_table.0
                };
                ported_results.extend(screen.window.0.to_le_bytes());
                ported_results.extend(screen.style.to_le_bytes());
                ported_results.extend(table_kept.to_le_bytes());
                ported_results.extend(OTHER_BYTES_CHANGED.to_le_bytes());
                extend_with_calls(&mut ported_results, &system);
                let menu_object = events.menu;
                assert_eq!(
                    events,
                    EventWindow {
                        menu: menu_object,
                        ..events_before
                    }
                );
                if reported != Reported::Screen {
                    let table_bytes_left = table
                        .handlers
                        .iter()
                        .flat_map(|handler| handler.0.to_le_bytes())
                        .filter(|byte| *byte != 0)
                        .count() as i16;
                    ported_results.extend(table_bytes_left.to_le_bytes());
                    ported_results.extend(OTHER_BYTES_CHANGED.to_le_bytes());
                }
                if reported == Reported::ScreenEventTableAndMenu {
                    ported_results.extend(menu_object.0.to_le_bytes());
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn screen_init_matches_the_original() {
    assert_window_building_matches("Screen_Init", |system, built| {
        screen_init(
            system,
            built.screen,
            INITIALISED_SCREEN_AT,
            built.making,
            BUILDING_COLORS_AT,
            built.colors,
        );
    });
}

#[test]
fn build_window_owned_matches_the_original() {
    assert_window_building_matches("build_window_owned", |system, built| {
        build_window_owned(
            system,
            built.screen,
            INITIALISED_SCREEN_AT,
            built.making,
            BUILDING_COLORS_AT,
            built.colors,
            built.owner,
        );
    });
}

#[test]
fn event_win_init_matches_the_original() {
    assert_window_building_reports(
        "EventWin_Init",
        |system, built| {
            event_win_init(
                system,
                built.screen,
                built.table,
                INITIALISED_SCREEN_AT,
                built.making,
                BUILDING_COLORS_AT,
                built.colors,
            );
        },
        Reported::ScreenAndEventTable,
    );
}

#[test]
fn build_window_1060_9e96_matches_the_original() {
    assert_window_building_reports(
        "build_window_1060_9e96",
        |system, built| {
            build_window_1060_9e96(
                system,
                built.screen,
                built.table,
                INITIALISED_SCREEN_AT,
                built.making,
                BUILDING_COLORS_AT,
                built.colors,
                built.owner,
            );
        },
        Reported::ScreenAndEventTable,
    );
}

#[test]
fn build_window_1060_983a_matches_the_original() {
    assert_window_building_reports(
        "build_window_1060_983a",
        |system, built| {
            build_window_1060_983a(
                system,
                built.screen,
                built.table,
                INITIALISED_SCREEN_AT,
                built.making,
                BUILDING_COLORS_AT,
                built.colors,
            );
        },
        Reported::ScreenAndEventTable,
    );
}

#[test]
fn build_window_1060_98d7_matches_the_original() {
    assert_window_building_reports(
        "build_window_1060_98d7",
        |system, built| {
            build_window_1060_98d7(
                system,
                built.screen,
                built.table,
                INITIALISED_SCREEN_AT,
                built.making,
                BUILDING_COLORS_AT,
                built.colors,
                built.owner,
            );
        },
        Reported::ScreenAndEventTable,
    );
}

/// Matches `oracle/groups/window_system.c`: the handle of the menu a window is given.
const MADE_WINDOW_MENU: Menu = Menu { handle: 0x0e1e };

/// What a routine that makes an event window object's window and gives it a menu is given
/// besides the system.
struct MenuMaking<'a, 'b> {
    window: &'a mut EventWindowParts,
    built: &'a WindowBuilding<'b>,
}

/// As `assert_window_building_reports` checks, for an event window object given a menu.
fn assert_menu_making_matches(routine: &str, make: fn(&mut NotingSystem, MenuMaking)) {
    assert_window_building_reports(
        routine,
        |system, built| {
            let mut window = EventWindowParts {
                screen: *built.screen,
                table: *built.table,
                events: *built.events,
            };
            make(
                system,
                MenuMaking {
                    window: &mut window,
                    built: &built,
                },
            );
            *built.screen = window.screen;
            *built.table = window.table;
            *built.events = window.events;
        },
        Reported::ScreenEventTableAndMenu,
    );
}

#[test]
fn init_and_set_1060_9e4d_matches_the_original() {
    assert_menu_making_matches("init_and_set_1060_9e4d", |system, made| {
        init_and_set_1060_9e4d(
            system,
            made.window,
            INITIALISED_SCREEN_AT,
            made.built.making,
            BUILDING_COLORS_AT,
            made.built.colors,
            FarPointer(MENU_OBJECT_MARK),
            &MADE_WINDOW_MENU,
        );
    });
}

#[test]
fn init_and_set_1060_988e_matches_the_original() {
    assert_menu_making_matches("init_and_set_1060_988e", |system, made| {
        init_and_set_1060_988e(
            system,
            made.window,
            INITIALISED_SCREEN_AT,
            made.built.making,
            BUILDING_COLORS_AT,
            made.built.colors,
            FarPointer(MENU_OBJECT_MARK),
            &MADE_WINDOW_MENU,
        );
    });
}

#[test]
fn init_and_set_1060_9931_matches_the_original() {
    assert_menu_making_matches("init_and_set_1060_9931", |system, made| {
        init_and_set_1060_9931(
            system,
            made.window,
            INITIALISED_SCREEN_AT,
            made.built.making,
            BUILDING_COLORS_AT,
            made.built.colors,
            made.built.owner,
            FarPointer(MENU_OBJECT_MARK),
            &MADE_WINDOW_MENU,
        );
    });
}

#[test]
fn init_and_set_1060_9f01_matches_the_original() {
    assert_menu_making_matches("init_and_set_1060_9f01", |system, made| {
        init_and_set_1060_9f01(
            system,
            made.window,
            INITIALISED_SCREEN_AT,
            made.built.making,
            BUILDING_COLORS_AT,
            made.built.colors,
            made.built.owner,
            FarPointer(MENU_OBJECT_MARK),
            &MADE_WINDOW_MENU,
        );
    });
}

/// Matches `oracle/groups/window_system.c`: the surface of the game window's drawing port.
const GAME_WINDOW_SURFACE: WindowRef = WindowRef(0x0d0d_0002);

/// Makes a game window's window with `make` over the screen and event table built, every
/// other byte of the object untouched, and checks that only those two parts change.
fn make_game_window(built: WindowBuilding, make: impl FnOnce(&mut GameWindowParts)) {
    const UNTOUCHED_BYTE: u8 = 0x5a;
    let mut window = game_window_of_all_bytes(UNTOUCHED_BYTE);
    window.port.window = GAME_WINDOW_SURFACE;
    window.screen = *built.screen;
    window.table = *built.table;
    window.events = *built.events;
    let before = window;
    make(&mut window);
    assert_eq!(
        window,
        GameWindowParts {
            screen: window.screen,
            table: window.table,
            events: window.events,
            ..before
        }
    );
    *built.screen = window.screen;
    *built.table = window.table;
    *built.events = window.events;
}

#[test]
fn game_win_init_matches_the_original() {
    assert_window_building_reports(
        "GameWin_Init",
        |system, built| {
            let (making, colors, owner) = (built.making, built.colors, built.owner);
            make_game_window(built, |window| {
                game_win_init(
                    system,
                    window,
                    INITIALISED_SCREEN_AT,
                    making,
                    BUILDING_COLORS_AT,
                    colors,
                    owner,
                );
            });
        },
        Reported::ScreenAndEventTable,
    );
}

#[test]
fn init_and_set_1060_a11e_matches_the_original() {
    assert_window_building_reports(
        "init_and_set_1060_a11e",
        |system, built| {
            let (making, colors) = (built.making, built.colors);
            make_game_window(built, |window| {
                init_and_set_1060_a11e(
                    system,
                    window,
                    INITIALISED_SCREEN_AT,
                    making,
                    BUILDING_COLORS_AT,
                    colors,
                    FarPointer(MENU_OBJECT_MARK),
                    &MADE_WINDOW_MENU,
                );
            });
        },
        Reported::ScreenEventTableAndMenu,
    );
}

#[test]
fn init_and_set_1060_a1f6_matches_the_original() {
    assert_window_building_reports(
        "init_and_set_1060_a1f6",
        |system, built| {
            let (making, colors, owner) = (built.making, built.colors, built.owner);
            make_game_window(built, |window| {
                init_and_set_1060_a1f6(
                    system,
                    window,
                    INITIALISED_SCREEN_AT,
                    making,
                    BUILDING_COLORS_AT,
                    colors,
                    owner,
                    FarPointer(MENU_OBJECT_MARK),
                    &MADE_WINDOW_MENU,
                );
            });
        },
        Reported::ScreenEventTableAndMenu,
    );
}

#[test]
fn build_window_with_port_matches_the_original() {
    assert_window_building_reports(
        "build_window_with_port",
        |system, built| {
            let (making, colors) = (built.making, built.colors);
            make_game_window(built, |window| {
                build_window_with_port(
                    system,
                    window,
                    INITIALISED_SCREEN_AT,
                    making,
                    BUILDING_COLORS_AT,
                    colors,
                );
            });
        },
        Reported::ScreenAndEventTable,
    );
}

#[test]
fn build_movie_window_1060_a56b_matches_the_original() {
    assert_window_building_matches("build_movie_window_1060_a56b", |system, built| {
        build_movie_window_1060_a56b(system, built.screen, INITIALISED_SCREEN_AT, built.making);
    });
}

#[test]
fn build_movie_window_1060_a5ef_matches_the_original() {
    assert_window_building_matches("build_movie_window_1060_a5ef", |system, built| {
        build_movie_window_1060_a5ef(
            system,
            built.screen,
            INITIALISED_SCREEN_AT,
            built.making,
            built.owner,
        );
    });
}

/// Each window with palettes at the ends of what 16 bits hold and between.
#[test]
fn screen_set_ctable_matches_the_original() {
    const COLORS_AT: FarPointer = FarPointer(0x1060_5000);
    const OTHER_BYTES_CHANGED: i16 = 0;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for window in WINDOWS {
        for palette in [0u16, 1, 0x0b21, 0x8000, 0xffff] {
            oracle_input.extend(window.to_le_bytes());
            oracle_input.extend(palette.to_le_bytes());
            let mut system = noting_system(0);
            let mut screen = Screen {
                window: WindowRef(window),
                color_table: FarPointer(0x5a5a_5a5a),
                disabled: 0x5a,
                ..Screen::default()
            };
            let screen_before = screen;
            screen_set_ctable(
                &mut system,
                &mut screen,
                COLORS_AT,
                &colors_of_palette(palette),
            );
            assert_eq!(
                screen,
                Screen {
                    color_table: screen.color_table,
                    ..screen_before
                }
            );
            let table_kept = if screen.color_table == COLORS_AT {
                0
            } else {
                screen.color_table.0
            };
            ported_results.extend(table_kept.to_le_bytes());
            ported_results.extend(OTHER_BYTES_CHANGED.to_le_bytes());
            extend_with_calls(&mut ported_results, &system);
        }
    }
    assert_matches_original("screen_set_ctable", &oracle_input, &ported_results);
}

/// Each surface the sheet may have; colours left out of one byte and of more, of which
/// the low eight bits count; places, widths and heights that differ from each other, at
/// nought, below it and at the ends of what 16 bits hold.
#[test]
fn sprite_extract_from_sheet_matches_the_original() {
    const NUMBERS: [[i16; 5]; 6] = [
        [0, 0, 0, 0, 0],
        [0xfd, 17, 33, 16, 24],
        [0x1fd, 640, 480, 1, 2],
        [-1, -5, -9, -16, -24],
        [0x80, i16::MAX, i16::MIN, i16::MAX, i16::MIN],
        [0x7f00, 3, 4, 5, 6],
    ];
    const SPRITE_BYTES_CHANGED: i16 = 0;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (variant, numbers) in NUMBERS.into_iter().enumerate() {
        let surface = cycled(&WINDOWS, variant);
        oracle_input.extend(surface.to_le_bytes());
        for number in numbers {
            oracle_input.extend(number.to_le_bytes());
        }
        let mut system = noting_system(0);
        let mut game = Game::blank();
        game.sprite_sheet.window = WindowRef(surface);
        let mut sprite = Sprite::EMPTY;
        let [transparent, x, y, width, height] = numbers;
        sprite_extract_from_sheet(
            &game,
            &mut system,
            &mut sprite,
            transparent,
            SheetPlace {
                x,
                y,
                width,
                height,
            },
        );
        assert_eq!(sprite, Sprite::EMPTY);
        ported_results.extend(SPRITE_BYTES_CHANGED.to_le_bytes());
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original("sprite_extract_from_sheet", &oracle_input, &ported_results);
}

/// A bar set up as the first control of a window: ids and areas at the ends of what 16
/// bits hold and between, styles of 16 bits and of more, and handles with and without
/// the top bit. The chains a control joins are compared with the routines that set a
/// control up.
#[test]
fn scrollbar_init_matches_the_original() {
    const FLAG_BEFORE: i16 = 0x7b7b;
    const WINDOW_ADDRESS: WindowRef = WindowRef(0x1060_1000);
    const IDS: [i16; 4] = [0, 21, i16::MIN, -1];
    const AREAS: [[i16; 4]; 3] = [[0, 0, 0, 0], [-7, 12, 640, i16::MAX], [300, 20, 316, 200]];
    const STYLES: [i32; 4] = [0, 1, 0x5000_0001, -2];
    const HANDLES: [i16; 3] = [0x0432, 0, -0x7edd];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (variant, id) in IDS.into_iter().enumerate() {
        for [left, top, right, bottom] in AREAS {
            for style in STYLES {
                let handle = cycled(&HANDLES, variant + style as usize % 3);
                let area = Rect {
                    left,
                    top,
                    right,
                    bottom,
                };
                for number in [id, left, top, right, bottom] {
                    oracle_input.extend(number.to_le_bytes());
                }
                oracle_input.extend(style.to_le_bytes());
                oracle_input.extend(handle.to_le_bytes());

                let mut system = noting_system(u32::from(handle as u16));
                let mut controls = Controls::default();
                let mut window = DialogWindow::default();
                let mut bar = ScrollBar {
                    unread_flag: FLAG_BEFORE,
                    ..ScrollBar::default()
                };
                let bar_before = bar;
                scrollbar_init(
                    &mut controls,
                    &mut system,
                    BAR_ADDRESS,
                    &mut bar,
                    &mut window,
                    &ScrollBarSetup {
                        window: WINDOW_ADDRESS,
                        id,
                        area,
                        style,
                    },
                );
                assert_eq!(
                    bar,
                    ScrollBar {
                        unread_flag: bar.unread_flag,
                        ..bar_before
                    }
                );
                let control = controls.get(BAR_ADDRESS).expect("the bar set up is kept");
                let is_alone_in_the_chain =
                    window.first_control == BAR_ADDRESS && control.next == FarPointer::NONE;
                for fact in [
                    i16::from(is_alone_in_the_chain),
                    control.kind,
                    control.id,
                    i16::from(control.window == WINDOW_ADDRESS),
                    control.area.left,
                    control.area.top,
                    control.area.right,
                    control.area.bottom,
                    control.system_window,
                ] {
                    ported_results.extend(fact.to_le_bytes());
                }
                ported_results.extend(control.initial_focus.to_le_bytes());
                ported_results.extend(bar.unread_flag.to_le_bytes());
                extend_with_calls(&mut ported_results, &system);
            }
        }
    }
    assert_matches_original("scrollbar_init", &oracle_input, &ported_results);
}

/// What a case of setting a control up gives.
#[derive(Clone, Copy)]
struct ControlCase {
    id: i16,
    area: Rect,
    handle: i16,
    number: i16,
    text: &'static [u8],
}

/// Ids and areas at the ends of what 16 bits hold and between, handles with and without
/// the top bit, a last number that is nought, one and more, and texts of no letters, of
/// some, and of as many as are compared.
///
/// Left out: areas and texts for which the area of a line of text, which the stand-in
/// for the system works out from the place and the letters, does not fit 16 bits.
fn control_cases() -> Vec<ControlCase> {
    const IDS: [i16; 4] = [0, 21, i16::MIN, -1];
    const AREAS: [[i16; 4]; 3] = [[0, 0, 0, 0], [-7, 12, 640, i16::MAX], [300, 20, 316, 200]];
    const HANDLES: [i16; 3] = [0x0432, 0, -0x7edd];
    const NUMBERS: [i16; 4] = [1, 0, 2, -1];
    const TEXTS: [&[u8]; 3] = [b"~Autosave", b"", b"Fifteen letters"];

    let mut cases = Vec::new();
    for (variant, id) in IDS.into_iter().enumerate() {
        for (shift, [left, top, right, bottom]) in AREAS.into_iter().enumerate() {
            for number in NUMBERS {
                let mixed = variant + shift + number as usize % 5;
                cases.push(ControlCase {
                    id,
                    area: Rect {
                        left,
                        top,
                        right,
                        bottom,
                    },
                    handle: cycled(&HANDLES, mixed),
                    number,
                    text: cycled(&TEXTS, mixed),
                });
            }
        }
    }
    cases
}

/// Where the original keeps the window of the control set up; any address does.
const SET_UP_WINDOW: WindowRef = WindowRef(0x1060_1000);

/// Runs `set_up` for each case on a window without controls, and compares what
/// `own_bytes` gives of the control's own, the control and the calls with the original's.
fn assert_control_setup_matches<Own: Default>(
    routine: &str,
    set_up: impl Fn(&mut Controls, &mut NotingSystem, ControlPlace, &mut Own, &ControlCase),
    own_bytes: impl Fn(&Own) -> Vec<u8>,
) {
    assert_control_setup_with_pictures_matches(routine, &[None], set_up, own_bytes);
}

/// Matches `oracle/groups/window_system.c`.
const SET_UP_COLORS: FarPointer = FarPointer(0x1060_3300);
const PICTURE_SURFACE: WindowRef = WindowRef(0x1060_3400);
const PICTURE_PIXELS: FarPointer = FarPointer(0x1060_3500);
const PICTURE_ROWS: FarPointer = FarPointer(0x1060_3600);

/// As `assert_control_setup_matches`, with each case run once for each size of the
/// picture the system loads, where the routine has it load one.
fn assert_control_setup_with_pictures_matches<Own: Default>(
    routine: &str,
    picture_sizes: &[Option<(i16, i16)>],
    set_up: impl Fn(&mut Controls, &mut NotingSystem, ControlPlace, &mut Own, &ControlCase),
    own_bytes: impl Fn(&Own) -> Vec<u8>,
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let cases_with_pictures = control_cases()
        .into_iter()
        .flat_map(|case| picture_sizes.iter().map(move |size| (case, *size)));
    for (case, picture_size) in cases_with_pictures {
        let area = case.area;
        for number in [
            case.id,
            area.left,
            area.top,
            area.right,
            area.bottom,
            case.handle,
            case.number,
        ] {
            oracle_input.extend(number.to_le_bytes());
        }
        let mut text_given = [0; TITLE_BYTES];
        text_given[..case.text.len()].copy_from_slice(case.text);
        oracle_input.extend(text_given);

        let mut system = noting_system(u32::from(case.handle as u16));
        if let Some((width, height)) = picture_size {
            oracle_input.extend(width.to_le_bytes());
            oracle_input.extend(height.to_le_bytes());
            system.pair = (width, height);
        }
        let mut controls = Controls::default();
        let mut window = DialogWindow::default();
        let mut own = Own::default();
        let place = ControlPlace {
            window: &mut window,
            window_address: SET_UP_WINDOW,
            address: BAR_ADDRESS,
        };
        set_up(&mut controls, &mut system, place, &mut own, &case);

        ported_results.extend(own_bytes(&own));
        let control = controls
            .get(BAR_ADDRESS)
            .expect("the control set up is kept");
        let is_alone_in_the_chain =
            window.first_control == BAR_ADDRESS && control.next == FarPointer::NONE;
        for fact in [
            i16::from(is_alone_in_the_chain),
            control.kind,
            control.id,
            i16::from(control.window == SET_UP_WINDOW),
            control.area.left,
            control.area.top,
            control.area.right,
            control.area.bottom,
            control.system_window,
        ] {
            ported_results.extend(fact.to_le_bytes());
        }
        ported_results.extend(control.initial_focus.to_le_bytes());
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

type RegionSetter = fn(&mut Controls, &mut NotingSystem, ControlPlace, &mut Region, i16, &Rect);

/// Every routine of the region starts as a routine that is not nought, so that clearing
/// each shows.
#[derive(Clone, Copy)]
struct RegionBefore(Region);

impl Default for RegionBefore {
    fn default() -> RegionBefore {
        const ROUTINE_BEFORE: Handler = Handler(0x5a5a_5a5a);
        RegionBefore(Region {
            on_enter: ROUTINE_BEFORE,
            on_leave: ROUTINE_BEFORE,
            on_click: ROUTINE_BEFORE,
            on_press: ROUTINE_BEFORE,
            on_double_click: ROUTINE_BEFORE,
        })
    }
}

#[test]
fn each_region_is_set_up_as_in_the_original() {
    const REGION_SETTERS: [(&str, RegionSetter); 3] = [
        ("sregion_init_1010_e8bc", sregion_init_1010_e8bc),
        ("sregion_init_1048_dfb0", sregion_init_1048_dfb0),
        ("sregion_init_1050_894a", sregion_init_1050_894a),
    ];
    for (routine, set_region_up) in REGION_SETTERS {
        assert_control_setup_matches(
            routine,
            |controls, system, place, region: &mut RegionBefore, case| {
                set_region_up(controls, system, place, &mut region.0, case.id, &case.area)
            },
            |region| {
                let region = region.0;
                [
                    region.on_enter,
                    region.on_leave,
                    region.on_click,
                    region.on_press,
                    region.on_double_click,
                ]
                .into_iter()
                .flat_map(|routine| routine.0.to_le_bytes())
                .collect()
            },
        );
    }
}

#[derive(Clone, Copy)]
struct CheckBoxBefore(CheckBox);

impl Default for CheckBoxBefore {
    fn default() -> CheckBoxBefore {
        CheckBoxBefore(CheckBox {
            on_change: Handler(0x5a5a_5a5a),
            checked: 0x5a5a,
            enabled: 0x5a5a,
        })
    }
}

#[test]
fn checkbox_init_matches_the_original() {
    assert_control_setup_matches(
        "checkbox_init",
        |controls, system, place, check_box: &mut CheckBoxBefore, case| {
            checkbox_init(
                controls,
                system,
                place,
                &mut check_box.0,
                case.id,
                case.area.left,
                case.area.top,
                case.text,
            )
        },
        |check_box| {
            let check_box = check_box.0;
            let mut bytes = check_box.on_change.0.to_le_bytes().to_vec();
            bytes.extend(check_box.checked.to_le_bytes());
            bytes.extend(check_box.enabled.to_le_bytes());
            bytes
        },
    );
}

#[derive(Clone, Copy)]
struct EditBoxBefore(EditBox);

impl Default for EditBoxBefore {
    fn default() -> EditBoxBefore {
        EditBoxBefore(EditBox {
            on_change: Handler(0x5a5a_5a5a),
            ..EditBox::default()
        })
    }
}

/// The area's left and bottom edges are given as the corner and its right edge as the
/// width, so that some areas pass the end of 16 bits, as the original's area does.
#[test]
fn sedit_box_init_matches_the_original() {
    assert_control_setup_matches(
        "SEditBox_Init",
        |controls, system, place, edit_box: &mut EditBoxBefore, case| {
            sedit_box_init(
                controls,
                system,
                place,
                &mut edit_box.0,
                case.id,
                case.area.left,
                case.area.bottom,
                case.area.right,
                case.text,
            )
        },
        |edit_box| edit_box.0.on_change.0.to_le_bytes().to_vec(),
    );
}

/// As for `SEditBox_Init`, with each number the system is given for whether to show the
/// box.
#[test]
fn edit_box_create_matches_the_original() {
    assert_control_setup_matches(
        "edit_box_create",
        |controls, system, place, edit_box: &mut EditBoxBefore, case| {
            edit_box_create(
                controls,
                system,
                place,
                &mut edit_box.0,
                case.id,
                (case.area.left, case.area.bottom),
                case.area.right,
                case.text,
                case.number,
            )
        },
        |edit_box| edit_box.0.on_change.0.to_le_bytes().to_vec(),
    );
}

#[test]
fn edit_box_init_1060_a95b_matches_the_original() {
    assert_control_setup_matches(
        "edit_box_init_1060_a95b",
        |controls, system, place, _: &mut (), case| {
            edit_box_init_1060_a95b(controls, system, place, case.id, &case.area, case.text)
        },
        |_| Vec::new(),
    );
}

#[test]
fn edit_box_init_1060_a9bc_matches_the_original() {
    assert_control_setup_matches(
        "edit_box_init_1060_a9bc",
        |controls, system, place, _: &mut (), case| {
            edit_box_init_1060_a9bc(
                controls,
                system,
                place,
                case.id,
                &case.area,
                case.text,
                case.number,
            )
        },
        |_| Vec::new(),
    );
}

type ImageButtonSetter = fn(
    &mut Controls,
    &mut NotingSystem,
    ControlPlace,
    &Screen,
    &mut ImageButton,
    i16,
    &ImageButtonLook,
);

#[derive(Clone, Copy)]
struct ImageButtonBefore(ImageButton);

impl Default for ImageButtonBefore {
    fn default() -> ImageButtonBefore {
        ImageButtonBefore(ImageButton {
            on_click: Handler(0x5a5a_5a5a),
            on_right_click: Handler(0x5a5a_5a5a),
            colors: FarPointer(0x5a5a_5a5a),
            remakes_faces: true,
            ..ImageButton::default()
        })
    }
}

/// Pictures without size, of a usual size, and of sizes that with the corner and the
/// margin pass the end of 16 bits, which the original's area keeps the low 16 bits of.
const PICTURE_SIZES: [Option<(i16, i16)>; 4] = [
    Some((0, 0)),
    Some((32, 17)),
    Some((i16::MAX, i16::MAX - 11)),
    Some((-3, i16::MIN)),
];

#[test]
fn each_image_button_is_set_up_as_in_the_original() {
    const IMAGE_BUTTON_SETTERS: [(&str, ImageButtonSetter); 5] = [
        ("image_button_init_1010_e976", image_button_init_1010_e976),
        ("image_button_init_1040_ada4", image_button_init_1040_ada4),
        ("image_button_init_1048_d532", image_button_init_1048_d532),
        ("image_button_init_1058_ba40", image_button_init_1058_ba40),
        ("image_button_init_1060_645c", image_button_init_1060_645c),
    ];
    let screen = Screen {
        color_table: SET_UP_COLORS,
        ..Screen::default()
    };
    for (routine, set_image_button_up) in IMAGE_BUTTON_SETTERS {
        assert_control_setup_with_pictures_matches(
            routine,
            &PICTURE_SIZES,
            |controls, system, place, button: &mut ImageButtonBefore, case| {
                let look = ImageButtonLook {
                    x: case.area.left,
                    y: case.area.top,
                    pressed_picture: case.number,
                    released_picture: case.number + 1,
                    first_color: case.area.right,
                    color_count: case.area.bottom,
                };
                set_image_button_up(
                    controls,
                    system,
                    place,
                    &screen,
                    &mut button.0,
                    case.id,
                    &look,
                )
            },
            |button| {
                let button = button.0;
                let mut bytes = button.on_click.0.to_le_bytes().to_vec();
                bytes.extend(button.on_right_click.0.to_le_bytes());
                bytes.extend(i16::from(button.colors == SET_UP_COLORS).to_le_bytes());
                bytes.push(u8::from(button.remakes_faces));
                bytes
            },
        );
    }
}

/// Matches `oracle/groups/window_system.c`.
const LOCKED_MEMORY_BASE: u32 = 0x1060_0000;
/// Matches `oracle/oracle_support.h`.
const MEMORY_HANDLE_COUNT: u32 = 16;

/// A radio set, and how often memory was held while it was set up.
#[derive(Clone, Copy)]
struct RadioSetBefore(RadioSet, u8);

impl Default for RadioSetBefore {
    fn default() -> RadioSetBefore {
        const ROUTINE_BEFORE: Handler = Handler(0x5a5a_5a5a);
        RadioSetBefore(
            RadioSet {
                on_change: ROUTINE_BEFORE,
                on_double_click: ROUTINE_BEFORE,
                on_right_button_down: ROUTINE_BEFORE,
                count: 0x5a5a,
                columns: 0x5a5a,
                current_item: 0x5a5a,
                items_handle: 0x5a5a,
                items: FarPointer(0x5a5a_5a5a),
            },
            0,
        )
    }
}

/// The area's top is given as the number of columns, and the case's last number as how
/// many names there are, each the case's text: none, one and two.
///
/// Left out: fewer than no names, which a slice cannot hold; the original hands such a
/// count to the system as it is.
#[test]
fn radioset_init_matches_the_original() {
    assert_control_setup_matches(
        "radioset_init",
        |controls, system, place, radios: &mut RadioSetBefore, case| {
            let names: &[&[u8]] = &[case.text, case.text];
            let name_count = case.number.clamp(0, 2) as usize;
            radioset_init(
                controls,
                system,
                place,
                &mut radios.0,
                case.id,
                &case.area,
                case.area.top,
                &names[..name_count],
            );
            radios.1 = system.memory_locks;
        },
        |radios| {
            let RadioSetBefore(radios, memory_locks) = *radios;
            let mut bytes = Vec::new();
            for routine in [
                radios.on_change,
                radios.on_double_click,
                radios.on_right_button_down,
            ] {
                bytes.extend(routine.0.to_le_bytes());
            }
            for number in [
                radios.count,
                radios.columns,
                radios.current_item,
                radios.items_handle,
            ] {
                bytes.extend(number.to_le_bytes());
            }
            bytes.extend(radios.items.0.to_le_bytes());
            bytes.push(memory_locks);
            bytes
        },
    );
}

#[derive(Clone, Copy)]
struct ListBoxBefore(ListBox);

impl Default for ListBoxBefore {
    fn default() -> ListBoxBefore {
        ListBoxBefore(ListBox {
            count: 0x5a5a,
            ..ListBox::default()
        })
    }
}

#[test]
fn listbox_init_matches_the_original() {
    assert_control_setup_matches(
        "listbox_init",
        |controls, system, place, list_box: &mut ListBoxBefore, case| {
            listbox_init(
                controls,
                system,
                place,
                &mut list_box.0,
                case.id,
                &case.area,
            )
        },
        |list_box| list_box.0.count.to_le_bytes().to_vec(),
    );
}

type PortSetter = fn(&mut NotingSystem, &mut Port);

const PORT_SETTERS: [(&str, PortSetter); 9] = [
    ("GRPort_Init_wh_1008_d6e7", grport_init_wh_1008_d6e7),
    ("GRPort_Init_wh_1010_ee8c", grport_init_wh_1010_ee8c),
    ("GRPort_Init_wh_1020_af30", grport_init_wh_1020_af30),
    ("GRPort_Init_wh_1040_b0c8", grport_init_wh_1040_b0c8),
    ("GRPort_Init_wh_1048_e613", grport_init_wh_1048_e613),
    ("GRPort_Init_wh_1050_91ea", grport_init_wh_1050_91ea),
    ("GRPort_Init_wh_1058_c064", grport_init_wh_1058_c064),
    ("GRPort_Init_wh_1060_65fc", grport_init_wh_1060_65fc),
    ("GRPort_Init_wh_1060_88c7", grport_init_wh_1060_88c7),
];

/// Each surface a port may have and each answer of the system, which the routines do not
/// read: the system is asked for a port of no width and no height, and nothing else
/// happens.
#[test]
fn each_port_is_left_without_a_surface_as_in_the_original() {
    for (routine, set_port_up) in PORT_SETTERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for surface in WINDOWS {
            for answer in INIT_ANSWERS {
                oracle_input.extend(surface.to_le_bytes());
                oracle_input.extend(answer.to_le_bytes());

                let mut system = noting_system(u32::from(answer as u16));
                let mut port = Port {
                    window: WindowRef(surface),
                    ..Port::default()
                };
                let port_before = port;
                set_port_up(&mut system, &mut port);
                ported_results.extend(i16::from(port != port_before).to_le_bytes());
                extend_with_calls(&mut ported_results, &system);
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// The routine reads nothing, so one case is all there is. The four bytes that change are
/// the two numbers the answer gives.
#[test]
fn col_child_extract_sprite_matches_the_original() {
    const CHANGED_BYTES: i16 = 4;

    let mut child = ChildWindow {
        tile_width: -1,
        tile_height: -1,
        ..ChildWindow::default()
    };
    let unchanged = child;
    col_child_extract_sprite(&mut child);
    assert_eq!(
        child,
        ChildWindow {
            tile_width: child.tile_width,
            tile_height: child.tile_height,
            ..unchanged
        }
    );
    let mut ported_results = Vec::new();
    for number in [child.tile_width, child.tile_height, CHANGED_BYTES] {
        ported_results.extend(number.to_le_bytes());
    }
    assert_matches_original("ColChild_ExtractSprite", &[0], &ported_results);
}

/// Matches `oracle/groups/window_system.c`.
const ORDER_FLAGS_SALT: usize = 74;

/// Three handles for the menu. The orders' flags hold a pattern beforehand, so a flag left
/// as it was shows.
#[test]
fn main_win_menu_release_orders_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for handle in [0i16, 0x0456, -2] {
        oracle_input.extend(handle.to_le_bytes());
        let mut game = Game::blank();
        game.order_flags = std::array::from_fn(|order| pattern_byte(order, ORDER_FLAGS_SALT));
        let mut system = quiet_system();
        main_win_menu_release_orders(&mut game, &mut system, &Menu { handle });
        ported_results.extend(game.order_flags);
        extend_with_calls(&mut ported_results, &system);
    }
    assert_eq!(ORDER_COUNT, 17);
    assert_matches_original("MainWin_MenuReleaseOrders", &oracle_input, &ported_results);
}

/// Each window, with menus, the menus that open from them and clicks that differ in every
/// number, so that one taken for another shows.
#[test]
fn main_win_right_mouse_click_matches_the_original() {
    const CLICKS: [[i16; 4]; 4] = [
        [0x0456, 0x0789, 10, 20],
        [-2, 0, -5, 300],
        [0, -1, 0, 0],
        [7, 0x7fff, i16::MAX, i16::MIN],
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for window in WINDOWS {
        for [handle, submenu, x, y] in CLICKS {
            oracle_input.extend(window.to_le_bytes());
            for number in [handle, submenu, x, y] {
                oracle_input.extend(number.to_le_bytes());
            }
            let mut game = Game::blank();
            game.event_window = WINDOW_OF_THE_EVENT;
            let mut system = quiet_system();
            system.answer = u32::from(submenu as u16);
            let screen = Screen {
                window: WindowRef(window),
                color_table: FarPointer::NONE,
                disabled: 0,
                ..Screen::default()
            };
            main_win_right_mouse_click(&game, &mut system, &screen, &Menu { handle }, x, y);
            extend_with_calls(&mut ported_results, &system);
        }
    }
    assert_matches_original("MainWin_RightMouseClick", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "MainWin_RightMouseClick reads the window whose event is handled")]
fn main_win_right_mouse_click_refuses_to_run_with_no_event_handled() {
    main_win_right_mouse_click(
        &Game::blank(),
        &mut quiet_system(),
        &Screen::default(),
        &Menu::default(),
        0,
        0,
    );
}

/// The button shown and hidden beforehand, and noted as shown with numbers other than
/// one; a button with a window of its own and one without, which the system is not asked
/// to hide or show.
#[test]
fn colony_win_timer_proc_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for visible_beforehand in [0i16, 1, -1, 2, 0x100] {
        for handle in [0i16, 0x0321, -7] {
            oracle_input.extend(visible_beforehand.to_le_bytes());
            oracle_input.extend(handle.to_le_bytes());
            let mut game = Game::blank();
            game.colony_control_visible = visible_beforehand;
            let mut system = quiet_system();
            let blinking_button = Control {
                system_window: handle,
                ..Control::default()
            };
            colony_win_timer_proc(&mut game, &mut system, &blinking_button);
            ported_results.extend(game.colony_control_visible.to_le_bytes());
            extend_with_calls(&mut ported_results, &system);
        }
    }
    assert_matches_original("ColonyWin_TimerProc", &oracle_input, &ported_results);
}

/// Clicks a screen's OK button.
type OkClickRoutine = fn(&mut Game, &mut NotingSystem, &mut EventWindow, i16);

/// The screen being the window whose event is handled and not; each kind of modal
/// window; a loop that runs, one that does not, and numbers of one byte and of two; the
/// number the click is given, which no screen reads.
#[test]
fn the_ok_clicks_match_the_original() {
    const ROUTINES: [(&str, OkClickRoutine); 2] = [
        ("EuropeWin_OnOKClick", europe_win_on_okclick),
        ("ColonyWin_OnOKClick", colony_win_on_okclick),
    ];
    const THE_SCREEN: WindowRef = WindowRef(0x1048_0200);

    for (routine, ported_routine) in ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for modal_window in WINDOWS {
            for running in [0i16, 1, -1, 0x100] {
                for is_event_handled in [false, true] {
                    for number in [0i16, 7, -1] {
                        oracle_input.extend(modal_window.to_le_bytes());
                        oracle_input.extend(running.to_le_bytes());
                        oracle_input.extend(i16::from(is_event_handled).to_le_bytes());
                        oracle_input.extend(number.to_le_bytes());

                        let mut game = Game::blank();
                        game.modal_window = WindowRef(modal_window);
                        if is_event_handled {
                            game.event_window = THE_SCREEN;
                        }
                        let mut system = NotingSystem {
                            calls: Vec::new(),
                            answer: 0,
                            letter_width: 0,
                            desktop: DESKTOPS[0],
                            pair: (0, 0),
                            music_time: None,
                            maximized: None,
                            window_size: None,
                            memory_locks: 0,
                            files: NotedFileCalls::default(),
                            cd_closings: 0,
                            memory_unlocks: 0,
                            picture_widths: None,
                            picture_heights: None,
                            made_ports_get_rows: false,
                            marks_cut_pictures: false,
                            disc: DiscPlayer::default(),
                            mouse_looks: None,
                            clicked_button: 0,
                            focus_object: None,
                        };
                        let mut screen = EventWindow {
                            running,
                            ..EventWindow::NOT_RUNNING
                        };
                        ported_routine(&mut game, &mut system, &mut screen, number);
                        let changed_bytes = running
                            .to_le_bytes()
                            .iter()
                            .zip(screen.running.to_le_bytes())
                            .filter(|(before, after)| **before != *after)
                            .count() as i16;
                        ported_results.extend(game.modal_window.0.to_le_bytes());
                        ported_results.extend(screen.running.to_le_bytes());
                        ported_results.extend(changed_bytes.to_le_bytes());
                        ported_results.push(system.calls.len() as u8);
                        let mut noted_bytes = Vec::new();
                        for noted in system.calls.iter().take(NOTED_CALLS) {
                            extend_with_noted_call(&mut noted_bytes, noted);
                        }
                        noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
                        ported_results.extend(noted_bytes);
                    }
                }
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Matches `oracle/groups/window_system.c`.
const NATION_CURRENT_BEFORE_THE_BAND: i16 = 2;

/// A picture shown at the window's corner, inside it and above and left of it, each of
/// the four numbers differing from the others; each power, none and a number that is no
/// power's; two windows and two surfaces.
#[test]
fn europe_win_europe_show_big_matches_the_original() {
    const SHOWN_AT: [[i16; 4]; 3] = [[0, 0, 640, 480], [13, 29, 301, 217], [-7, -19, 100, 90]];
    const NATIONS: [i16; 6] = [0, 1, 2, 3, -1, 9];
    const WINDOW_AND_SURFACE: [(u32, u32); 2] = [(0x1234_5678, 0x0bad_cafe), (1, 0x7fff_0002)];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for shown_at in SHOWN_AT {
        for nation in NATIONS {
            for (window, surface) in WINDOW_AND_SURFACE {
                oracle_input.extend(shown_at.into_iter().flat_map(i16::to_le_bytes));
                oracle_input.extend(nation.to_le_bytes());
                oracle_input.extend(window.to_le_bytes());
                oracle_input.extend(surface.to_le_bytes());

                let mut game = Game::blank();
                game.current.nation = NATION_CURRENT_BEFORE_THE_BAND;
                let mut system = NotingSystem {
                    calls: Vec::new(),
                    answer: 0,
                    letter_width: 0,
                    desktop: DESKTOPS[0],
                    pair: (0, 0),
                    music_time: None,
                    maximized: None,
                    window_size: None,
                    memory_locks: 0,
                    files: NotedFileCalls::default(),
                    cd_closings: 0,
                    memory_unlocks: 0,
                    picture_widths: None,
                    picture_heights: None,
                    made_ports_get_rows: false,
                    marks_cut_pictures: false,
                    disc: DiscPlayer::default(),
                    mouse_looks: None,
                    clicked_button: 0,
                    focus_object: None,
                };
                let window_port = Port {
                    window: WindowRef(surface),
                    ..Port::default()
                };
                let screen = Screen {
                    window: WindowRef(window),
                    color_table: FarPointer::NONE,
                    disabled: 0,
                    ..Screen::default()
                };
                let [left, top, right, bottom] = shown_at;
                europe_win_europe_show_big(
                    &mut game,
                    &mut system,
                    &EuropeWindow { nation },
                    &window_port,
                    &screen,
                    &Rect {
                        left,
                        top,
                        right,
                        bottom,
                    },
                );
                ported_results.extend(game.current.nation.to_le_bytes());
                ported_results.push(system.calls.len() as u8);
                let mut noted_bytes = Vec::new();
                for noted in system.calls.iter().take(NOTED_CALLS) {
                    extend_with_noted_call(&mut noted_bytes, noted);
                }
                noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
                ported_results.extend(noted_bytes);
            }
        }
    }
    assert_matches_original("EuropeWin_EuropeShowBig", &oracle_input, &ported_results);
}

/// Matches the popup scripts of `oracle/groups/window_system.c`.
const ARENA_BYTES: usize = 0x800;
const SCRIPT_STEPS: usize = 6;
const STEP_TEXT_BYTES: usize = 12;
const POPUP_HEAP_KIND: u8 = 9;

/// One thing a popup is given to show, or asked.
#[derive(Clone, Copy)]
enum Step {
    AddItem(&'static [u8], i16),
    FindItem(i16),
    AddLine(&'static [u8]),
    SetTitle(&'static [u8]),
    AddButton(&'static [u8]),
    AddEdit {
        label: &'static [u8],
        text: Option<&'static [u8]>,
        letter_limit: i16,
    },
    SetList {
        rows: i16,
        width: i16,
    },
    GreyItem(i16, i16),
    HiliteItem(i16, i16),
    CheckItem(i16, i16),
    AskChecked(i16),
    ChooseItem(i16),
    AddCheck(&'static [u8], i16, i16),
    FindEdit(i16),
    UngreyItems,
    UnhiliteItems,
}

/// A popup with an empty block and what it is given, one step after the other.
#[derive(Clone)]
struct Script {
    answer: u32,
    letter_width: i16,
    arena_used: u16,
    arena_avail: u16,
    flags: i16,
    item_margin: i16,
    item_width: i16,
    label_width: i16,
    edit_width: i16,
    extra_button_count: i16,
    counted_already: i16,
    steps: Vec<Step>,
}

impl Script {
    /// A script for a popup that holds nothing, with room for everything in its block.
    fn of(steps: &[Step]) -> Script {
        Script {
            answer: 0,
            letter_width: 0,
            arena_used: 0,
            arena_avail: ARENA_BYTES as u16,
            flags: 0,
            item_margin: 0,
            item_width: 0,
            label_width: 0,
            edit_width: 0,
            extra_button_count: 0,
            counted_already: 0,
            steps: steps.to_vec(),
        }
    }
}

fn padded_text(text: &[u8]) -> [u8; STEP_TEXT_BYTES] {
    let mut padded = [0; STEP_TEXT_BYTES];
    padded[..text.len()].copy_from_slice(text);
    assert_eq!(
        padded[STEP_TEXT_BYTES - 1],
        0,
        "a step's text needs its ending"
    );
    padded
}

fn extend_with_step(bytes: &mut Vec<u8>, step: Option<Step>) {
    const NO_TEXT: &[u8] = b"";
    let (kind, numbers, has_text, text, label): (u8, [i16; 2], bool, &[u8], &[u8]) = match step {
        None => (0, [0, 0], false, NO_TEXT, NO_TEXT),
        Some(Step::AddItem(text, id)) => (1, [id, 0], false, text, NO_TEXT),
        Some(Step::FindItem(id)) => (2, [id, 0], false, NO_TEXT, NO_TEXT),
        Some(Step::AddLine(text)) => (3, [0, 0], false, text, NO_TEXT),
        Some(Step::SetTitle(text)) => (4, [0, 0], false, text, NO_TEXT),
        Some(Step::AddButton(label)) => (5, [0, 0], false, NO_TEXT, label),
        Some(Step::AddEdit {
            label,
            text,
            letter_limit,
        }) => (
            6,
            [letter_limit, 0],
            text.is_some(),
            text.unwrap_or(NO_TEXT),
            label,
        ),
        Some(Step::SetList { rows, width }) => (7, [rows, width], false, NO_TEXT, NO_TEXT),
        Some(Step::GreyItem(id, greyed)) => (8, [id, greyed], false, NO_TEXT, NO_TEXT),
        Some(Step::HiliteItem(id, hilited)) => (9, [id, hilited], false, NO_TEXT, NO_TEXT),
        Some(Step::CheckItem(id, checked)) => (10, [id, checked], false, NO_TEXT, NO_TEXT),
        Some(Step::AskChecked(id)) => (11, [id, 0], false, NO_TEXT, NO_TEXT),
        Some(Step::ChooseItem(id)) => (12, [id, 0], false, NO_TEXT, NO_TEXT),
        Some(Step::AddCheck(text, id, checked)) => (13, [id, checked], false, text, NO_TEXT),
        Some(Step::FindEdit(index)) => (14, [index, 0], false, NO_TEXT, NO_TEXT),
        Some(Step::UngreyItems) => (15, [0, 0], false, NO_TEXT, NO_TEXT),
        Some(Step::UnhiliteItems) => (16, [0, 0], false, NO_TEXT, NO_TEXT),
    };
    for number in numbers {
        bytes.extend(number.to_le_bytes());
    }
    bytes.push(kind);
    bytes.push(u8::from(has_text));
    bytes.extend(padded_text(text));
    bytes.extend(padded_text(label));
}

fn extend_with_script(bytes: &mut Vec<u8>, script: &Script) {
    assert!(script.steps.len() <= SCRIPT_STEPS);
    bytes.extend(script.answer.to_le_bytes());
    bytes.extend(script.letter_width.to_le_bytes());
    bytes.extend(script.arena_used.to_le_bytes());
    bytes.extend(script.arena_avail.to_le_bytes());
    for number in [
        script.flags,
        script.item_margin,
        script.item_width,
        script.label_width,
        script.edit_width,
        script.extra_button_count,
        script.counted_already,
    ] {
        bytes.extend(number.to_le_bytes());
    }
    for step in 0..SCRIPT_STEPS {
        extend_with_step(bytes, script.steps.get(step).copied());
    }
}

fn scripted_popup(script: &Script) -> Popup {
    Popup {
        flags: script.flags,
        item_margin: script.item_margin,
        item_width: script.item_width,
        label_width: script.label_width,
        edit_width: script.edit_width,
        extra_button_count: script.extra_button_count,
        line_count: script.counted_already,
        item_count: script.counted_already,
        edit_count: script.counted_already,
        arena: Heap {
            kind: POPUP_HEAP_KIND,
            owns_memory: true,
            memory: Some(vec![0; ARENA_BYTES]),
            is_locked: true,
            used: script.arena_used,
            size: script.arena_avail,
            avail: script.arena_avail,
        },
        ..Popup::default()
    }
}

/// What the step's routine gives, as the 32 bits an answer has it in: a place in the
/// popup's block, a number, or nought.
fn run_step(system: &mut NotingSystem, popup: &mut Popup, font: &Font, step: Step) -> [u8; 4] {
    const NOTHING: [u8; 4] = [0; 4];
    match step {
        Step::AddItem(text, id) => {
            held_place_bytes(Some(popup_item(system, popup, font, text, id)))
        }
        Step::FindItem(id) => held_place_bytes(popup_find_item(popup, id)),
        Step::AddLine(text) => held_place_bytes(Some(popup_string(popup, text))),
        Step::SetTitle(text) => {
            popup_set_title(popup, text);
            NOTHING
        }
        Step::AddButton(label) => {
            popup_button(popup, label);
            NOTHING
        }
        Step::AddEdit {
            label,
            text,
            letter_limit,
        } => held_place_bytes(Some(popup_edit(
            system,
            popup,
            font,
            label,
            text,
            letter_limit,
        ))),
        Step::SetList { rows, width } => {
            popup_set_list(system, popup, font, rows, width);
            NOTHING
        }
        Step::GreyItem(id, greyed) => {
            popup_grey(popup, id, greyed);
            NOTHING
        }
        Step::HiliteItem(id, hilited) => {
            popup_hilite(popup, id, hilited);
            NOTHING
        }
        Step::CheckItem(id, checked) => {
            popup_set_check(popup, id, checked);
            NOTHING
        }
        Step::AskChecked(id) => i32::from(popup_get_check(popup, id)).to_le_bytes(),
        Step::ChooseItem(id) => {
            popup_set_active(popup, id);
            NOTHING
        }
        Step::AddCheck(text, id, checked) => {
            held_place_bytes(Some(popup_check(system, popup, font, text, id, checked)))
        }
        Step::FindEdit(index) => held_place_bytes(list_find_by_field6(popup, index)),
        Step::UngreyItems => {
            clear_list_bit_1(popup);
            NOTHING
        }
        Step::UnhiliteItems => {
            clear_list_bit_2(popup);
            NOTHING
        }
    }
}

fn run_script(script: &Script) -> Popup {
    run_script_noting(script).0
}

/// The popup after the script, and the answer's bytes for it.
fn script_system(script: &Script) -> NotingSystem {
    NotingSystem {
        calls: Vec::new(),
        answer: script.answer,
        letter_width: script.letter_width,
        desktop: DESKTOPS[0],
        pair: (0, 0),
        music_time: None,
        maximized: None,
        window_size: None,
        memory_locks: 0,
        files: NotedFileCalls::default(),
        cd_closings: 0,
        memory_unlocks: 0,
        picture_widths: None,
        picture_heights: None,
        made_ports_get_rows: false,
        marks_cut_pictures: false,
        disc: DiscPlayer::default(),
        mouse_looks: None,
        clicked_button: 0,
        focus_object: None,
    }
}

/// The popup as the oracle's `write_scripted_popup` writes it.
fn scripted_popup_answer(popup: &Popup) -> Vec<u8> {
    let mut bytes = Vec::new();
    for place in [
        popup.title,
        popup.chosen_item,
        popup.first_item,
        popup.last_item,
        popup.first_line,
        popup.first_edit,
    ]
    .into_iter()
    .chain(popup.extra_button_labels)
    {
        bytes.extend(held_place_bytes(place));
    }
    for number in [
        popup.flags,
        popup.line_count,
        popup.edit_count,
        popup.item_count,
        popup.extra_button_count,
        popup.list_width,
        popup.list_height,
        popup.list_rows,
        popup.item_width,
        popup.label_width,
        popup.edit_width,
    ] {
        bytes.extend(number.to_le_bytes());
    }
    bytes.extend(popup.arena.used.to_le_bytes());
    bytes.extend(popup.arena.avail.to_le_bytes());
    bytes.extend(
        popup
            .arena
            .memory
            .as_ref()
            .expect("a scripted popup has a block"),
    );
    bytes
}

fn run_script_noting(script: &Script) -> (Popup, Vec<u8>) {
    let mut system = script_system(script);
    let font = Font {
        handle: 0,
        height: 0,
    };
    let mut popup = scripted_popup(script);
    let mut bytes = Vec::new();
    for step in 0..SCRIPT_STEPS {
        let given_by_step = script.steps.get(step).map_or([0; 4], |&step| {
            run_step(&mut system, &mut popup, &font, step)
        });
        bytes.extend(given_by_step);
    }
    bytes.extend(scripted_popup_answer(&popup));
    (popup, bytes)
}

fn assert_scripts_match(routine: &str, scripts: &[Script]) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for script in scripts {
        extend_with_script(&mut oracle_input, script);
        ported_results.extend(run_script_noting(script).1);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Answers of the system for a text's length or a line's height; the last two with the
/// letter widths below wrap the widths the routines add up.
const MEASURES: [u32; 5] = [0, 9, 50, 0x7fe0, 0xfff0];
const LETTER_WIDTHS: [i16; 3] = [0, 7, -2];
/// Widths a popup may have already: none, below and above what the steps add, the
/// largest, and one below nought.
const WIDTHS_ALREADY: [i16; 5] = [0, 40, 100, i16::MAX, -5];

#[test]
fn popup_item_matches_the_original() {
    let items = [
        Step::AddItem(b"", 0),
        Step::AddItem(b"Yes", 1),
        Step::AddItem(b"No thanks", -1),
        Step::AddItem(b"", 7),
        Step::AddItem(b"Eleven long", 0x1234),
        Step::AddItem(b"Yes", 1),
    ];
    let mut scripts = Vec::new();
    for item_count in 0..=items.len() {
        scripts.push(Script::of(&items[..item_count]));
        scripts.push(Script::of(&items[items.len() - item_count..]));
    }
    for (variant, answer) in MEASURES.into_iter().enumerate() {
        for letter_width in LETTER_WIDTHS {
            for item_width in WIDTHS_ALREADY {
                scripts.push(Script {
                    answer,
                    letter_width,
                    item_width,
                    item_margin: cycled(&[0, 3, -40, 0x7000], variant),
                    counted_already: cycled(&[0, 5, i16::MAX, -2], variant),
                    arena_used: cycled(&[0, 10, 0x300], variant),
                    arena_avail: cycled(&[ARENA_BYTES as u16, 5, 0x30, 0], variant),
                    ..Script::of(&items[1..5])
                });
            }
        }
    }
    assert_scripts_match("Popup_item", &scripts);
}

/// Matches `oracle/groups/window_system.c`.
const STALE_TEXT_PLACE: usize = 0x7ff;
const STALE_NUMBER: i16 = 0x5a5a;
const STALE_POURED_LINE: PouredLine = PouredLine {
    text: Some(STALE_TEXT_PLACE),
    length: STALE_NUMBER,
    x: STALE_NUMBER,
    y: STALE_NUMBER,
};
const WHOLE_LINE_FLAGS: i16 = 3;
const SPACE: u8 = b' ';
const POUR_RIGHT_MARGIN: i16 = 6;

/// A popup given lines of text, each line then given its flags, and where its text
/// starts and how wide it is.
struct PourCase {
    script: Script,
    line_flags: [i16; SCRIPT_STEPS],
    text_left: i16,
    text_top: i16,
    width: i16,
}

impl PourCase {
    fn bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        extend_with_script(&mut bytes, &self.script);
        for number in self
            .line_flags
            .into_iter()
            .chain([self.text_left, self.text_top, self.width])
        {
            bytes.extend(number.to_le_bytes());
        }
        bytes
    }

    fn lines(&self) -> impl Iterator<Item = (&'static [u8], i16)> + '_ {
        self.script
            .steps
            .iter()
            .zip(self.line_flags)
            .map(|(step, flags)| match step {
                Step::AddLine(text) => (*text, flags),
                _ => panic!("a pour case is given only lines"),
            })
    }

    /// Whether the original would never end: some word of a wrapped line, or the empty
    /// text of a wrapped line without words, is wider than the room on a whole line.
    /// Every text grows with its letters here, so a word that fits alone fits wherever
    /// it starts a line.
    fn never_ends(&self) -> bool {
        let room = self.width - POUR_RIGHT_MARGIN;
        let measure =
            |letters: usize| self.script.answer as i16 + self.script.letter_width * letters as i16;
        self.lines()
            .filter(|&(_, flags)| flags & WHOLE_LINE_FLAGS == 0)
            .any(|(text, _)| {
                let mut words = text
                    .split(|&letter| letter == SPACE)
                    .filter(|w| !w.is_empty());
                let has_words = text.iter().any(|&letter| letter != SPACE);
                let empty_is_too_wide = !has_words && measure(0) > room;
                empty_is_too_wide || words.any(|word| measure(word.len()) > room)
            })
    }
}

fn place_held_at(memory: &[u8], place: usize) -> Option<usize> {
    let offset = u16::from_le_bytes([memory[place], memory[place + 1]]);
    let segment = u16::from_le_bytes([memory[place + 2], memory[place + 3]]);
    (segment != 0).then_some(usize::from(offset))
}

fn flag_the_lines(popup: &mut Popup, line_flags: &[i16]) {
    let mut line = popup.first_line;
    let memory = popup
        .arena
        .memory
        .as_mut()
        .expect("a scripted popup has a block");
    for &flags in line_flags {
        let Some(place) = line else { break };
        memory[place + LINE_FLAGS..place + LINE_FLAGS + 2].copy_from_slice(&flags.to_le_bytes());
        line = place_held_at(memory, place + LINE_NEXT);
    }
}

fn poured_popup(case: &PourCase, system: &mut NotingSystem) -> Popup {
    let font = Font {
        handle: 0,
        height: 0,
    };
    let mut popup = scripted_popup(&case.script);
    for &step in &case.script.steps {
        run_step(system, &mut popup, &font, step);
    }
    flag_the_lines(&mut popup, &case.line_flags);
    popup.text_left = case.text_left;
    popup.text_top = case.text_top;
    popup.width = case.width;
    popup.poured_lines = PouredLines([STALE_POURED_LINE; POURED_LINE_SLOTS]);
    system.calls.clear();
    popup
}

fn poured_answer(case: &PourCase) -> Vec<u8> {
    let mut system = script_system(&case.script);
    let mut popup = poured_popup(case, &mut system);
    let height = popup_string_pour_calculate(&mut system, &mut popup);
    let slots = popup.poured_lines.0;
    let mut bytes = height.to_le_bytes().to_vec();
    for slot in slots {
        bytes.extend(held_place_bytes(slot.text));
    }
    for numbers in [
        slots.map(|slot| slot.length),
        slots.map(|slot| slot.x),
        slots.map(|slot| slot.y),
    ] {
        for number in numbers {
            bytes.extend(number.to_le_bytes());
        }
    }
    extend_with_calls(&mut bytes, &system);
    bytes.extend(scripted_popup_answer(&popup));
    bytes
}

/// Texts of a line: words of every length, spaces before, after and between them, one
/// word too long to wrap, and none at all.
const POURED_TEXTS: [&[u8]; 11] = [
    b"one two",
    b"a b c d e f",
    b"",
    b"  lead in",
    b"trail  ",
    b"ab  cd   ef",
    b"Eleven-long",
    b"x",
    b"wide words",
    b"   ",
    b"go on to it",
];
/// Every pair of the two flags that show a line whole, with other flags beside them.
const POURED_LINE_FLAGS: [i16; 8] = [0, 1, 2, 3, 4, -4, -1, 0x10];

/// Measures below nought, as the system's 16-bit answer gives them.
const NEGATIVE_THREE: u32 = 0xfffd;
const NEGATIVE_NINE: u32 = 0xfff7;

/// Widths, letter widths and measures stay small, so the oracle's 32-bit arithmetic
/// and the original's 16-bit arithmetic agree; letter widths are not below nought, so
/// whether a case never ends can be told from its words alone.
#[test]
fn popup_string_pour_calculate_matches_the_original() {
    let mut dice = Dice(0x9017);
    let cases: Vec<PourCase> = (0..3000)
        .map(|_| random_pour_case(&mut dice, &POURED_TEXTS))
        .collect();
    let oracle_input: Vec<u8> = cases.iter().flat_map(PourCase::bytes).collect();
    let ported_results: Vec<u8> = cases.iter().flat_map(poured_answer).collect();
    assert_matches_original("Popup_StringPourCalculate", &oracle_input, &ported_results);
}

/// A popup of up to six lines of the given texts that the original lays out to an end.
fn random_pour_case(dice: &mut Dice, texts: &[&'static [u8]]) -> PourCase {
    loop {
        let line_count = dice.roll(SCRIPT_STEPS as u32 + 1) as usize;
        let steps: Vec<Step> = (0..line_count)
            .map(|_| Step::AddLine(dice.pick(texts)))
            .collect();
        let mut line_flags = [0; SCRIPT_STEPS];
        for flags in &mut line_flags {
            *flags = if dice.one_in(2) {
                0
            } else {
                dice.pick(&POURED_LINE_FLAGS)
            };
        }
        let case = PourCase {
            script: Script {
                answer: dice.pick(&[0, 1, 4, 9, NEGATIVE_THREE, NEGATIVE_NINE]),
                letter_width: dice.pick(&[0, 1, 2, 3, 5, 8]),
                ..Script::of(&steps)
            },
            line_flags,
            text_left: dice.pick(&[0, 5, -3, 100]),
            text_top: dice.pick(&[0, 7, -20, 200]),
            width: dice.pick(&[-10, 0, 6, 7, 10, 12, 16, 20, 25, 33, 50, 100, 400]),
        };
        if !case.never_ends() {
            return case;
        }
    }
}

/// Matches `oracle/groups/window_system.c`.
const POURED_SURFACE: u32 = 0x5c00;

/// A popup laid out as for `Popup_StringPourCalculate`, then given its colours and the
/// place of its box.
struct PourDrawCase {
    pour: PourCase,
    text_color: i16,
    highlight_color: i16,
    box_left: i16,
    box_top: i16,
    /// Letters added to the length of every line laid out, so that a line can run on past
    /// the ending of its text.
    added_length: i16,
}

impl PourDrawCase {
    fn bytes(&self) -> Vec<u8> {
        let mut bytes = self.pour.bytes();
        for number in [
            self.text_color,
            self.highlight_color,
            self.box_left,
            self.box_top,
            self.added_length,
        ] {
            bytes.extend(number.to_le_bytes());
        }
        bytes
    }
}

fn poured_drawing_answer(case: &PourDrawCase) -> Vec<u8> {
    let mut system = script_system(&case.pour.script);
    let mut popup = poured_popup(&case.pour, &mut system);
    popup_string_pour_calculate(&mut system, &mut popup);
    for line in &mut popup.poured_lines.0 {
        if line.text.is_none() {
            break;
        }
        line.length += case.added_length;
    }
    popup.text_color = case.text_color;
    popup.highlight_color = case.highlight_color;
    popup.box_left = case.box_left;
    popup.box_top = case.box_top;
    popup.window.port.window = WindowRef(POURED_SURFACE);
    system.calls.clear();
    popup_string_pour_draw(&mut system, &mut popup);
    let mut bytes = Vec::new();
    extend_with_calls(&mut bytes, &system);
    bytes.extend(scripted_popup_answer(&popup));
    bytes
}

/// Texts with the marks that switch colours and stop a line: at the start, the end and
/// between words, alone, doubled, and in lines that wrap.
const MARKED_TEXTS: [&[u8]; 14] = [
    b"a {b} c",
    b"{x}",
    b"go|no more",
    b"}{ ab",
    b"|",
    b"pay {9} now",
    b"{one} two|",
    b"a b|c d e",
    b"{{x}}",
    b"x}",
    b"one two",
    b"",
    b"wide {word}",
    b"ab | cd ef",
];

const STOP_MARK: u8 = b'|';

/// A line stopped by a `|` leaves a zero at its end. Lines are run on past the ending of
/// their text only where none has one: the zero would then land on a place the block
/// holds, which the oracle holds as a 32-bit pointer and the port as its place in the
/// block, so the two could not be compared.
#[test]
fn popup_string_pour_draw_matches_the_original() {
    let mut dice = Dice(0xd7a3);
    let cases: Vec<PourDrawCase> = (0..3000)
        .map(|_| {
            let pour = random_pour_case(&mut dice, &MARKED_TEXTS);
            let can_run_on = !pour.lines().any(|(text, _)| text.contains(&STOP_MARK));
            PourDrawCase {
                text_color: dice.pick(&[0, 7, 0xff, 0x1234]),
                highlight_color: dice.pick(&[0, 15, 0x80, -2]),
                box_left: dice.pick(&[0, 9, -4, 300]),
                box_top: dice.pick(&[0, 11, -6, 250]),
                added_length: if can_run_on && dice.one_in(3) {
                    dice.pick(&[1, 2, 5])
                } else {
                    0
                },
                pour,
            }
        })
        .collect();
    let oracle_input: Vec<u8> = cases.iter().flat_map(PourDrawCase::bytes).collect();
    let ported_results: Vec<u8> = cases.iter().flat_map(poured_drawing_answer).collect();
    assert_matches_original("Popup_StringPourDraw", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "Popup_StringPourDraw reads line 64 of 64")]
fn popup_string_pour_draw_refuses_to_read_past_the_slots() {
    let mut system = script_system(&Script::of(&[Step::AddLine(b"x")]));
    let mut popup = poured_popup(
        &PourCase {
            script: Script::of(&[Step::AddLine(b"x")]),
            line_flags: [0; SCRIPT_STEPS],
            text_left: 0,
            text_top: 0,
            width: 100,
        },
        &mut system,
    );
    let first_line = popup.first_line.expect("the popup has a line");
    let text = place_held_at(popup.arena.memory.as_ref().unwrap(), first_line + LINE_TEXT);
    popup.poured_lines = PouredLines(
        [PouredLine {
            text,
            ..PouredLine::default()
        }; POURED_LINE_SLOTS],
    );
    popup_string_pour_draw(&mut system, &mut popup);
}

#[test]
#[should_panic(expected = "Popup_StringPourCalculate never ends: a word is wider than the popup")]
fn popup_string_pour_calculate_refuses_a_word_wider_than_the_popup() {
    let case = PourCase {
        script: Script {
            letter_width: 4,
            ..Script::of(&[Step::AddLine(b"a b"), Step::AddLine(b"too-wide")])
        },
        line_flags: [0; SCRIPT_STEPS],
        text_left: 0,
        text_top: 0,
        width: 30,
    };
    assert!(case.never_ends());
    poured_answer(&case);
}

#[test]
#[should_panic(expected = "Popup_StringPourCalculate pours line 64 of 64")]
fn popup_string_pour_calculate_refuses_more_lines_than_it_has_slots() {
    let mut system = script_system(&Script::of(&[]));
    let mut popup = scripted_popup(&Script::of(&[]));
    for _ in 0..POURED_LINE_SLOTS {
        popup_string(&mut popup, b"x");
    }
    popup.width = 100;
    let all_whole = [WHOLE_LINE_FLAGS; POURED_LINE_SLOTS];
    flag_the_lines(&mut popup, &all_whole);
    popup_string_pour_calculate(&mut system, &mut popup);
}

/// Matches `oracle/groups/window_system.c`.
const PICTURE_STEPS: usize = 4;
const UNWRITTEN_BLOCK_BYTE: u8 = 0x5a;

#[derive(Clone, Copy)]
struct PictureStep {
    sprite: u32,
    id: i16,
    text: Option<&'static [u8]>,
}

/// A popup with no pictures yet, given its gap, pictures' width and count, then pictures
/// added to it. Its block holds a mark where nothing has been put. The oracle lays the
/// block out as the game does; see its runner.
struct PictureCase {
    script: Script,
    gap: i16,
    picture_width: i16,
    picture_count: i16,
    pictures: Vec<PictureStep>,
}

impl PictureCase {
    fn bytes(&self) -> Vec<u8> {
        assert!(self.pictures.len() <= PICTURE_STEPS);
        let script = &self.script;
        let mut bytes = Vec::new();
        bytes.extend(script.answer.to_le_bytes());
        bytes.extend(script.letter_width.to_le_bytes());
        bytes.extend(script.arena_used.to_le_bytes());
        bytes.extend(script.arena_avail.to_le_bytes());
        for number in [
            self.gap,
            self.picture_width,
            self.picture_count,
            self.pictures.len() as i16,
        ] {
            bytes.extend(number.to_le_bytes());
        }
        for step in 0..PICTURE_STEPS {
            let picture = self.pictures.get(step).copied().unwrap_or(PictureStep {
                sprite: 0,
                id: 0,
                text: None,
            });
            bytes.extend(picture.sprite.to_le_bytes());
            bytes.extend(picture.id.to_le_bytes());
            bytes.extend(i16::from(picture.text.is_some()).to_le_bytes());
            bytes.extend(padded_text(picture.text.unwrap_or(b"")));
        }
        bytes
    }

    fn ported_answer(&self) -> Vec<u8> {
        let mut system = script_system(&self.script);
        let mut popup = Popup {
            horizontal_gap: self.gap,
            picture_width: self.picture_width,
            picture_count: self.picture_count,
            ..scripted_popup(&self.script)
        };
        popup.arena.memory = Some(vec![UNWRITTEN_BLOCK_BYTE; ARENA_BYTES]);
        let mut bytes = Vec::new();
        for step in 0..PICTURE_STEPS {
            let added = self.pictures.get(step).map(|picture| {
                popup_sprite(
                    &mut system,
                    &mut popup,
                    FarPointer(picture.sprite),
                    picture.id,
                    picture.text,
                )
            });
            bytes.extend(held_place_bytes(added));
        }
        bytes.extend(held_place_bytes(popup.first_picture));
        bytes.extend(held_place_bytes(popup.chosen_picture));
        for number in [popup.picture_width, popup.picture_count] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.extend(popup.arena.used.to_le_bytes());
        bytes.extend(popup.arena.avail.to_le_bytes());
        bytes.extend(popup.arena.memory.expect("a scripted popup has a block"));
        bytes
    }
}

/// Pictures with and without text, an empty text, ids and sprites of every size; each
/// number of pictures; then three at a time under each measure, letter width, width
/// already and gap, with counts that wrap and blocks too small for what is added.
#[test]
fn popup_sprite_matches_the_original() {
    const PICTURES: [PictureStep; 5] = [
        PictureStep {
            sprite: 0x1234_5678,
            id: 3,
            text: None,
        },
        PictureStep {
            sprite: 0,
            id: -1,
            text: Some(b"Hi"),
        },
        PictureStep {
            sprite: 0xffff_ffff,
            id: 0,
            text: Some(b""),
        },
        PictureStep {
            sprite: 0x0007_0040,
            id: i16::MAX,
            text: Some(b"Eleven long"),
        },
        PictureStep {
            sprite: 1,
            id: i16::MIN,
            text: None,
        },
    ];
    const GAPS: [i16; 4] = [0, 4, -40, 0x7000];
    let plain = |pictures: &[PictureStep]| PictureCase {
        script: Script::of(&[]),
        gap: 0,
        picture_width: 0,
        picture_count: 0,
        pictures: pictures.to_vec(),
    };
    let mut cases = Vec::new();
    for picture_count in 0..=PICTURE_STEPS {
        cases.push(plain(&PICTURES[..picture_count]));
        cases.push(plain(&PICTURES[PICTURES.len() - picture_count..]));
    }
    for (variant, answer) in MEASURES.into_iter().enumerate() {
        for letter_width in LETTER_WIDTHS {
            for picture_width in WIDTHS_ALREADY {
                for gap in GAPS {
                    cases.push(PictureCase {
                        script: Script {
                            answer,
                            letter_width,
                            arena_used: cycled(&[0, 10, 0x300], variant),
                            arena_avail: cycled(&[ARENA_BYTES as u16, 5, 0x30, 0], variant),
                            ..Script::of(&[])
                        },
                        gap,
                        picture_width,
                        picture_count: cycled(&[0, 5, i16::MAX, -2], variant),
                        pictures: PICTURES[1..4].to_vec(),
                    });
                }
            }
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in &cases {
        oracle_input.extend(case.bytes());
        ported_results.extend(case.ported_answer());
    }
    assert_matches_original("Popup_sprite", &oracle_input, &ported_results);
}

#[test]
fn popup_find_item_matches_the_original() {
    const IDS: [i16; 5] = [3, 7, 3, 0, -1];
    const SOUGHT: [i16; 6] = [3, 7, 0, -1, 99, 4];
    let mut scripts = Vec::new();
    for item_count in [0, 1, 2, IDS.len()] {
        for sought in SOUGHT {
            let mut steps: Vec<Step> = IDS[..item_count]
                .iter()
                .map(|&id| Step::AddItem(b"item", id))
                .collect();
            steps.push(Step::FindItem(sought));
            scripts.push(Script::of(&steps));
        }
    }
    scripts.push(Script::of(&[
        Step::FindItem(2),
        Step::AddItem(b"a", 2),
        Step::FindItem(2),
        Step::AddItem(b"b", 2),
        Step::FindItem(2),
        Step::FindItem(0),
    ]));
    assert_scripts_match("Popup_find_item", &scripts);
}

#[test]
fn popup_string_matches_the_original() {
    const LINES: [&[u8]; 12] = [
        b"", b"^", b"^^", b"^a", b"^^a", b"a^", b"^^^x", b"plain", b"a^^b", b"^ ^", b"x", b"^^^^",
    ];
    let mut scripts = Vec::new();
    for flags in [0, 0x1000, 1, 2, 3, -1] {
        for line in LINES {
            scripts.push(Script {
                flags,
                ..Script::of(&[Step::AddLine(line)])
            });
        }
    }
    for (variant, lines) in LINES.chunks(SCRIPT_STEPS).enumerate() {
        let steps: Vec<Step> = lines.iter().map(|&line| Step::AddLine(line)).collect();
        for counted_already in [0, 63, i16::MAX, -1] {
            scripts.push(Script {
                counted_already,
                arena_used: cycled(&[0, 0x21], variant),
                arena_avail: cycled(&[ARENA_BYTES as u16, 12], variant),
                ..Script::of(&steps)
            });
        }
    }
    assert_scripts_match("Popup_string", &scripts);
}

#[test]
fn popup_set_title_matches_the_original() {
    const TITLES: [&[u8]; 3] = [b"", b"T", b"Eleven long"];
    let mut scripts = Vec::new();
    for first in TITLES {
        for second in TITLES {
            for (arena_used, arena_avail) in [(0, ARENA_BYTES as u16), (7, 3)] {
                scripts.push(Script {
                    arena_used,
                    arena_avail,
                    ..Script::of(&[Step::SetTitle(first), Step::SetTitle(second)])
                });
            }
        }
    }
    assert_scripts_match("Popup_set_title", &scripts);
}

#[test]
fn popup_button_matches_the_original() {
    const LABELS: [&[u8]; 4] = [b"", b"OK", b"Cancel", b"Eleven long"];
    let mut scripts = Vec::new();
    for extra_button_count in [0, 1, 2, 3, 4, i16::MAX] {
        for button_count in 0..=LABELS.len() {
            let steps: Vec<Step> = LABELS[..button_count]
                .iter()
                .map(|&label| Step::AddButton(label))
                .collect();
            scripts.push(Script {
                extra_button_count,
                ..Script::of(&steps)
            });
        }
    }
    assert_scripts_match("Popup_button", &scripts);
}

#[test]
#[should_panic(expected = "Popup_button writes label -1 of the 3 a popup keeps")]
fn a_popup_with_fewer_than_no_extra_buttons_is_refused_another() {
    run_script(&Script {
        extra_button_count: -1,
        ..Script::of(&[Step::AddButton(b"OK")])
    });
}

#[test]
fn popup_edit_matches_the_original() {
    const LABELS: [&[u8]; 3] = [b"", b"Name:", b"Ten longer"];
    const TEXTS: [Option<&[u8]>; 4] = [None, Some(b""), Some(b"abc"), Some(b"Eleven long")];
    /// None, fewer than, as many as and more than a text's letters, the most a box
    /// takes, and two that are cut to it.
    const LETTER_LIMITS: [i16; 8] = [0, 1, 3, 5, 11, 0xff, 0x100, i16::MAX];
    let mut scripts = Vec::new();
    for label in LABELS {
        for text in TEXTS {
            for letter_limit in LETTER_LIMITS {
                scripts.push(Script {
                    answer: 6,
                    letter_width: 3,
                    ..Script::of(&[Step::AddEdit {
                        label,
                        text,
                        letter_limit,
                    }])
                });
            }
        }
    }
    let boxes: Vec<Step> = (0..SCRIPT_STEPS)
        .map(|place| Step::AddEdit {
            label: cycled(&LABELS, place + 1),
            text: cycled(&TEXTS, place),
            letter_limit: cycled(&LETTER_LIMITS, place + 2),
        })
        .collect();
    for (variant, answer) in MEASURES.into_iter().enumerate() {
        for letter_width in LETTER_WIDTHS {
            for width_already in WIDTHS_ALREADY {
                scripts.push(Script {
                    answer,
                    letter_width,
                    label_width: width_already,
                    edit_width: cycled(&WIDTHS_ALREADY, variant),
                    counted_already: cycled(&[0, 5, i16::MAX, -2], variant),
                    arena_used: cycled(&[0, 10], variant),
                    arena_avail: cycled(&[ARENA_BYTES as u16, 5, 0x130], variant),
                    ..Script::of(&boxes)
                });
            }
        }
    }
    for letter_limit in [-1, -0x100, i16::MIN] {
        scripts.push(Script {
            answer: 6,
            ..Script::of(&[Step::AddEdit {
                label: b"Name:",
                text: None,
                letter_limit,
            }])
        });
    }
    assert_scripts_match("Popup_edit", &scripts);
}

#[test]
#[should_panic(expected = "Popup_edit copies -1 letters into a box for typing in")]
fn a_box_given_text_and_room_for_fewer_than_no_letters_is_refused() {
    run_script(&Script::of(&[Step::AddEdit {
        label: b"Name:",
        text: Some(b"abc"),
        letter_limit: -1,
    }]));
}

#[test]
fn popup_set_list_matches_the_original() {
    const ROWS: [i16; 6] = [0, 1, 8, -1, 0x4000, i16::MIN];
    const LIST_WIDTHS: [i16; 3] = [0, 200, -3];
    let mut scripts = Vec::new();
    for answer in MEASURES {
        for rows in ROWS {
            for width in LIST_WIDTHS {
                for flags in [0, 0x1000, 0x83, -1] {
                    scripts.push(Script {
                        answer,
                        flags,
                        ..Script::of(&[Step::SetList { rows, width }])
                    });
                }
            }
        }
    }
    assert_scripts_match("Popup_set_list", &scripts);
}

/// Everything a popup is given keeps to its own chain and count when given in turn.
#[test]
fn what_a_popup_is_given_in_turn_matches_the_original() {
    let steps = [
        Step::AddLine(b"^Choose:"),
        Step::AddItem(b"First", 4),
        Step::AddEdit {
            label: b"Name:",
            text: Some(b"abc"),
            letter_limit: 8,
        },
        Step::SetTitle(b"Title"),
        Step::AddButton(b"More"),
        Step::FindItem(4),
    ];
    let mut scripts = Vec::new();
    for rotation in 0..steps.len() {
        let mut rotated = steps;
        rotated.rotate_left(rotation);
        scripts.push(Script {
            answer: 9,
            letter_width: 7,
            ..Script::of(&rotated)
        });
        scripts.push(Script {
            answer: 9,
            ..Script::of(&[rotated, steps].concat()[rotation..rotation + SCRIPT_STEPS])
        });
    }
    assert_scripts_match("Popup_item", &scripts);
}

/// Three items, two with the same id and the last without text, then `steps`.
fn scripts_on_three_items(routine: &str, steps_of: impl Fn(i16, i16) -> Vec<Step>) {
    /// Ids the items have, twice or once, and ids none has.
    const IDS: [i16; 4] = [5, 8, 0, -1];
    /// Nought, one, and numbers whose low byte or low bit is nought.
    const SWITCHES: [i16; 5] = [0, 1, -1, 0x100, 2];
    let items = [
        Step::AddItem(b"First", 5),
        Step::AddItem(b"Second", 5),
        Step::AddItem(b"", 8),
    ];
    let mut scripts = Vec::new();
    for id in IDS {
        for switch in SWITCHES {
            let steps = steps_of(id, switch);
            scripts.push(Script::of(&[&items[..], &steps[..]].concat()));
            scripts.push(Script::of(&steps));
        }
    }
    assert_scripts_match(routine, &scripts);
}

#[test]
fn popup_grey_matches_the_original() {
    scripts_on_three_items("Popup_grey", |id, greyed| {
        vec![Step::GreyItem(id, greyed), Step::GreyItem(8, greyed)]
    });
}

#[test]
fn popup_hilite_matches_the_original() {
    scripts_on_three_items("Popup_hilite", |id, hilited| {
        vec![
            Step::HiliteItem(id, 1),
            Step::HiliteItem(id, hilited),
            Step::HiliteItem(8, hilited),
        ]
    });
}

#[test]
fn popup_set_check_matches_the_original() {
    scripts_on_three_items("Popup_set_check", |id, checked| {
        vec![
            Step::CheckItem(id, 1),
            Step::CheckItem(id, checked),
            Step::CheckItem(8, checked),
        ]
    });
}

#[test]
fn popup_get_check_matches_the_original() {
    scripts_on_three_items("Popup_get_check", |id, checked| {
        vec![
            Step::CheckItem(5, checked),
            Step::HiliteItem(8, 1),
            Step::AskChecked(id),
        ]
    });
}

#[test]
fn popup_set_active_matches_the_original() {
    scripts_on_three_items("Popup_set_active", |id, _| {
        vec![Step::ChooseItem(8), Step::ChooseItem(id)]
    });
}

#[test]
fn popup_check_matches_the_original() {
    let mut scripts = Vec::new();
    for flags in [0, 5, 0x1002, -1] {
        for checked in [0, 1, -1, 0x100] {
            scripts.push(Script {
                flags,
                answer: 9,
                letter_width: 7,
                ..Script::of(&[
                    Step::AddCheck(b"First", 3, checked),
                    Step::AddCheck(b"", 4, checked),
                    Step::AddItem(b"Third", 5),
                    Step::AskChecked(3),
                    Step::AskChecked(4),
                    Step::AskChecked(5),
                ])
            });
        }
    }
    assert_scripts_match("Popup_check", &scripts);
}

#[test]
fn list_find_by_field6_matches_the_original() {
    let a_box = Step::AddEdit {
        label: b"Name:",
        text: None,
        letter_limit: 4,
    };
    let mut scripts = Vec::new();
    for counted_already in [0, 7, -1] {
        for box_count in 0..=3 {
            for index in [0, 1, 2, 3, 7, 8, -1] {
                let mut steps = vec![a_box; box_count];
                steps.push(Step::FindEdit(index));
                scripts.push(Script {
                    counted_already,
                    ..Script::of(&steps)
                });
            }
        }
    }
    assert_scripts_match("list_find_by_field6", &scripts);
}

#[test]
fn each_clearing_of_a_flag_of_every_item_matches_the_original() {
    let marked_items = [
        Step::AddCheck(b"First", 5, 1),
        Step::AddItem(b"", 8),
        Step::GreyItem(5, 1),
        Step::HiliteItem(5, 1),
        Step::HiliteItem(8, 1),
    ];
    for (routine, clearing) in [
        ("clear_list_bit_1", Step::UngreyItems),
        ("clear_list_bit_2", Step::UnhiliteItems),
    ] {
        let scripts = [
            Script::of(&[clearing]),
            Script::of(&[&marked_items[..], &[clearing]].concat()),
            Script::of(&[&marked_items[..3], &[clearing]].concat()),
        ];
        assert_scripts_match(routine, &scripts);
    }
}

#[test]
fn popup_set_heap_matches_the_original() {
    const COUNTS: [u16; 4] = [0, 100, 0x1af4, 0xffff];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for used in COUNTS {
        for size_asked in COUNTS {
            for owns_memory in [false, true] {
                for has_block in [false, true] {
                    for is_locked in [false, true] {
                        let size = used.wrapping_add(3);
                        let avail = size_asked.wrapping_add(1);
                        for number in [used, size, avail, size_asked] {
                            oracle_input.extend(number.to_le_bytes());
                        }
                        oracle_input.extend([
                            u8::from(owns_memory),
                            u8::from(has_block),
                            u8::from(is_locked),
                            0,
                        ]);
                        let mut popup = Popup {
                            arena: Heap {
                                kind: 0,
                                owns_memory,
                                memory: has_block.then(|| vec![0; ARENA_BYTES]),
                                is_locked,
                                used,
                                size,
                                avail,
                            },
                            ..Popup::default()
                        };
                        popup_set_heap(&mut popup, size_asked);
                        ported_results.extend([
                            popup.arena.kind,
                            u8::from(popup.arena.owns_memory),
                            u8::from(popup.arena.memory.is_some()),
                            u8::from(popup.arena.is_locked),
                        ]);
                        for number in [popup.arena.used, popup.arena.size, popup.arena.avail] {
                            ported_results.extend(number.to_le_bytes());
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("Popup_set_heap", &oracle_input, &ported_results);
}

/// Matches `oracle/groups/window_system.c`: the texts stored for what is drawn.
const STORED_TEXTS: i16 = 64;
const NATION_CURRENT_BEFORE_DRAWING: i16 = 2;

const NO_NUMBERS: [i16; 2] = [0; 2];

/// One case of something drawn on a window, as the oracle's runner reads it.
#[derive(Clone, Copy)]
struct DrawnCase {
    window: u32,
    surface: u32,
    port_width: i16,
    inside: [i16; 4],
    numbers: [i16; 6],
    more: [i16; 10],
    font_handle: i16,
    font_height: i16,
    fill_color: i16,
    text_length: i16,
    letter_width: i16,
    music_time: Option<(i16, i16)>,
}

impl DrawnCase {
    const PLAIN: DrawnCase = DrawnCase {
        window: 0x1234_5678,
        surface: 0x0bad_cafe,
        port_width: 640,
        inside: [13, 29, 601, 417],
        numbers: [0; 6],
        more: [0; 10],
        font_handle: 0x71,
        font_height: 9,
        fill_color: 0xa3,
        text_length: 3,
        letter_width: 5,
        music_time: None,
    };

    fn bytes(&self) -> Vec<u8> {
        let (minutes, seconds) = self.music_time.unwrap_or((0, 0));
        let mut bytes = Vec::new();
        bytes.extend(self.window.to_le_bytes());
        bytes.extend(self.surface.to_le_bytes());
        let numbers = [self.port_width]
            .into_iter()
            .chain(self.inside)
            .chain(self.numbers)
            .chain([
                self.font_handle,
                self.font_height,
                self.fill_color,
                self.text_length,
                self.letter_width,
                i16::from(self.music_time.is_some()),
                minutes,
                seconds,
            ])
            .chain(self.more);
        bytes.extend(numbers.flat_map(i16::to_le_bytes));
        bytes
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        let text_bytes = (0..STORED_TEXTS)
            .flat_map(|number| [b'A' + (number % 26) as u8, b'a' + (number / 26) as u8, 0])
            .collect();
        game.text_pool = TextPool {
            heap: Heap::locked_over(text_bytes),
            count: STORED_TEXTS,
            ..TextPool::empty()
        };
        let font_with = |handle| Font {
            handle,
            height: self.font_height,
        };
        game.fonts = Fonts {
            small: font_with(self.font_handle),
            heading: font_with(self.font_handle + 1),
            report: font_with(self.font_handle + 2),
            info_small: font_with(self.font_handle + 3),
            info_large: font_with(self.font_handle + 4),
            tiny: font_with(self.font_handle + 5),
            report_small: font_with(self.font_handle + 6),
            title: font_with(self.font_handle + 7),
            number: font_with(self.font_handle + 8),
        };
        game.draw_color = self.fill_color as u8;
        for (number, picture) in game.icon_sprites.iter_mut().enumerate() {
            picture.bounds.left = number as i16;
            picture.area.right = 6 + (number % 7) as i16;
            picture.area.bottom = 10;
        }
        game.current.nation = NATION_CURRENT_BEFORE_DRAWING;
        game
    }

    fn system(&self) -> NotingSystem {
        NotingSystem {
            calls: Vec::new(),
            answer: self.text_length as u32,
            letter_width: self.letter_width,
            desktop: DESKTOPS[0],
            pair: (0, 0),
            music_time: self.music_time,
            maximized: None,
            window_size: None,
            memory_locks: 0,
            files: NotedFileCalls::default(),
            cd_closings: 0,
            memory_unlocks: 0,
            picture_widths: None,
            picture_heights: None,
            made_ports_get_rows: false,
            marks_cut_pictures: false,
            disc: DiscPlayer::default(),
            mouse_looks: None,
            clicked_button: 0,
            focus_object: None,
        }
    }

    fn port(&self) -> Port {
        Port {
            width: self.port_width,
            window: WindowRef(self.surface),
            ..Port::default()
        }
    }

    fn screen(&self) -> Screen {
        Screen {
            window: WindowRef(self.window),
            color_table: FarPointer::NONE,
            disabled: 0,
            ..Screen::default()
        }
    }

    fn frame(&self) -> ChildWindow {
        let [left, top, right, bottom] = self.inside;
        ChildWindow {
            rect: Rect {
                left,
                top,
                right,
                bottom,
            },
            ..ChildWindow::default()
        }
    }
}

/// Compares what `draw` has the system do for each case, and the two numbers it gives,
/// with the original routine. A routine that gives no numbers gives `NO_NUMBERS`.
fn assert_drawn_as_the_original(
    routine: &str,
    cases: &[DrawnCase],
    draw: impl Fn(&DrawnCase, &mut Game, &mut NotingSystem) -> [i16; 2],
) {
    assert_drawn_with_more_as_the_original(routine, cases, |case, game, system| {
        (draw(case, game, system), Vec::new())
    });
}

/// A case of a routine whose runner reads more after the drawn case.
trait DrawnCaseWithMore {
    fn drawn(&self) -> &DrawnCase;
    fn more_input(&self) -> Vec<u8>;
}

impl DrawnCaseWithMore for DrawnCase {
    fn drawn(&self) -> &DrawnCase {
        self
    }

    fn more_input(&self) -> Vec<u8> {
        Vec::new()
    }
}

/// As [`assert_drawn_as_the_original`], for a runner that reads more after each case and
/// writes more before what was drawn: `draw` gives the two numbers and that more.
fn assert_drawn_with_more_as_the_original<Case: DrawnCaseWithMore>(
    routine: &str,
    cases: &[Case],
    draw: impl Fn(&Case, &mut Game, &mut NotingSystem) -> ([i16; 2], Vec<u8>),
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in cases {
        let drawn = case.drawn();
        oracle_input.extend(drawn.bytes());
        oracle_input.extend(case.more_input());

        let mut game = drawn.game();
        let mut system = drawn.system();
        let (numbers, more_answer) = draw(case, &mut game, &mut system);
        ported_results.extend(more_answer);
        assert!(
            system.calls.len() <= NOTED_CALLS,
            "a case of {routine} makes {} calls, more than are compared",
            system.calls.len()
        );
        ported_results.extend(game.current.nation.to_le_bytes());
        ported_results.extend(numbers.into_iter().flat_map(i16::to_le_bytes));
        ported_results.push(system.calls.len() as u8);
        let mut noted_bytes = Vec::new();
        for noted in system.calls.iter().take(NOTED_CALLS) {
            extend_with_noted_call(&mut noted_bytes, noted);
        }
        noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
        ported_results.extend(noted_bytes);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Two windows that differ in every value a case gives besides the routine's numbers.
fn drawn_windows() -> [DrawnCase; 2] {
    [
        DrawnCase::PLAIN,
        DrawnCase {
            window: 1,
            surface: 0x7fff_0002,
            port_width: 333,
            inside: [-7, -19, 100, 90],
            font_handle: 0x203,
            font_height: 14,
            fill_color: 0x1ff,
            text_length: 0,
            letter_width: 8,
            ..DrawnCase::PLAIN
        },
    ]
}

/// Counts of nought, less, one, two digits and five; each place; colours of one byte and
/// of more; with a box and without; fonts of even and odd height.
///
/// Left out: places and lengths that take a sum past 16 bits, where the oracle's 32-bit
/// `int` and the game's 16-bit one part.
#[test]
fn put_label_matches_the_original() {
    const COUNTS: [i16; 7] = [0, -1, -300, 1, 12, 999, 32767];
    const PLACES: [(i16, i16); 3] = [(0, 0), (41, 77), (-5, -9)];
    const COLORS: [i16; 3] = [0xc, 0xff, 0x1fe];
    const BOXED: [i16; 3] = [0, 1, -2];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for count in COUNTS {
            for (x, y) in PLACES {
                for color in COLORS {
                    for boxed in BOXED {
                        cases.push(DrawnCase {
                            numbers: [count, x, y, color, boxed, 0],
                            ..window
                        });
                    }
                }
            }
        }
    }
    assert_drawn_as_the_original("PutLabel", &cases, |case, game, system| {
        let [count, x, y, color, boxed, _] = case.numbers;
        put_label(
            system,
            &case.port(),
            &game.fonts.small,
            count,
            x,
            y,
            color,
            boxed,
        );
        NO_NUMBERS
    });
}

/// Tracks of one digit, two, nought and a negative number, in each window.
#[test]
fn cdcontrol_win_draw_track_matches_the_original() {
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for track in [1i16, 9, 10, 27, 0, -3] {
            cases.push(DrawnCase {
                numbers: [track, 0, 0, 0, 0, 0],
                ..window
            });
        }
    }
    assert_drawn_as_the_original("CDControlWin_DrawTrack", &cases, |case, game, system| {
        let window = CdControlWindow {
            track: case.numbers[0],
            ..CdControlWindow::default()
        };
        cdcontrol_win_draw_track(
            game,
            system,
            &case.port(),
            &case.screen(),
            &case.frame(),
            &window,
        );
        NO_NUMBERS
    });
}

/// The music window's buttons, from one before the first to one past the last, each with
/// tracks at the ends of the disc and between, and every state of the window; the disc of
/// none, one and 27 tracks. The window's event is being handled in all but the cases of a
/// button the window does not have.
#[test]
fn cdcontrol_win_button_proc_matches_the_original() {
    const BUTTONS: std::ops::RangeInclusive<i16> = 0x63..=0x6a;
    const TRACKS: [i16; 4] = [1, 2, 27, 0x101];
    const DISCS: [i16; 3] = [0, 1, 27];
    let mut cases = Vec::new();
    let mut variant = 0;
    for button in BUTTONS {
        for track in TRACKS {
            for states in 0..8 {
                let is_the_event_window = (0x64..=0x69).contains(&button) || states & 1 == 0;
                let window = cycled(&drawn_windows(), variant);
                let mut more = [0; 10];
                more[0] = cycled(&DISCS, variant);
                cases.push(DrawnCase {
                    numbers: [button, track, states, 0, 0, i16::from(is_the_event_window)],
                    more,
                    ..window
                });
                variant += 1;
            }
        }
    }

    assert_drawn_with_more_as_the_original(
        "CDControlWin_ButtonProc",
        &cases,
        |case, game, system| {
            let [button, track, states, _, _, is_the_event_window] = case.numbers;
            if is_the_event_window != 0 {
                game.event_window = CLICKED_WINDOW_OBJECT;
            }
            system.disc.track_count = case.more[0];
            let parts = music_window_parts(case);
            let mut window = CdControlWindow {
                track,
                paused: states & 1,
                stopped: states >> 1 & 1,
                tray_open: states >> 2 & 1,
                ..CdControlWindow::default()
            };
            cdcontrol_win_button_proc(game, system, &parts, &mut window, button);
            let (tracks_played, last_track) = take_tracks_played(system);
            let more = [
                window.paused,
                window.stopped,
                window.tray_open,
                tracks_played,
                system.disc.player_calls,
            ];
            (
                [window.track, last_track],
                more.into_iter().flat_map(i16::to_le_bytes).collect(),
            )
        },
    );
}

#[test]
#[should_panic(expected = "CDControlWin_ButtonProc works the disc for no window")]
fn a_music_button_of_no_window_is_refused() {
    let case = DrawnCase::PLAIN;
    let parts = music_window_parts(&case);
    let mut window = CdControlWindow::default();
    cdcontrol_win_button_proc(
        &Game::blank(),
        &mut case.system(),
        &parts,
        &mut window,
        0x64,
    );
}

/// The music window as the case draws it.
fn music_window_parts(case: &DrawnCase) -> ChildWindowParts {
    ChildWindowParts {
        window: GameWindowParts {
            port: case.port(),
            screen: case.screen(),
            table: EventTable::EMPTY,
            events: EventWindow::NOT_RUNNING,
            dialog: DialogWindow::default(),
            game: GameWindow::default(),
        },
        frame: case.frame(),
        message: OwnMessage::BLANK,
        minimize_button: ImageButton::default(),
    }
}

/// A time that is not known; seconds below ten, ten, and above; minutes of nought, one
/// digit, two and three, the most the system's byte of minutes holds.
#[test]
fn cdcontrol_win_draw_time_matches_the_original() {
    const TIMES: [Option<(i16, i16)>; 8] = [
        None,
        Some((0, 0)),
        Some((0, 9)),
        Some((3, 10)),
        Some((4, 7)),
        Some((12, 59)),
        Some((99, 5)),
        Some((255, 255)),
    ];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for music_time in TIMES {
            cases.push(DrawnCase {
                music_time,
                ..window
            });
        }
    }
    assert_drawn_as_the_original("CDControlWin_DrawTime", &cases, |case, game, system| {
        cdcontrol_win_draw_time(game, system, &case.port(), &case.screen(), &case.frame());
        NO_NUMBERS
    });
}

/// Ports of even, odd and no width, and one of negative width, whose half the original
/// rounds towards nought.
const PORT_WIDTHS: [i16; 5] = [640, 333, 0, 1, -7];

/// Each stored text in turn as the title, on ports of every kind of width.
///
/// Left out: a text number at or past the count of stored texts, which `strings` is
/// checked with by itself.
#[test]
fn report_win_colony_report_top_matches_the_original() {
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for port_width in PORT_WIDTHS {
            for title in [0i16, 1, 25, 26, 63] {
                cases.push(DrawnCase {
                    port_width,
                    numbers: [title, 0, 0, 0, 0, 0],
                    ..window
                });
            }
        }
    }
    assert_drawn_as_the_original("ReportWin_ColonyReportTop", &cases, |case, game, system| {
        game.misc_words[51] = case.numbers[0];
        report_win_colony_report_top(game, system, &case.port(), &case.frame());
        NO_NUMBERS
    });
}

/// Titles and headings that all differ, each power, none and a number that is no power's.
#[test]
fn report_win_ship_report_top_matches_the_original() {
    const TEXTS: [[i16; 5]; 2] = [[5, 6, 7, 8, 9], [63, 40, 0, 27, 13]];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for port_width in PORT_WIDTHS {
            for [title, ship, cargo, location, destination] in TEXTS {
                for nation in [0i16, 1, 2, 3, -1, 9] {
                    cases.push(DrawnCase {
                        port_width,
                        numbers: [title, ship, cargo, location, destination, nation],
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("ReportWin_ShipReportTop", &cases, |case, game, system| {
        let [title, ship, cargo, location, destination, nation] = case.numbers;
        game.misc_words[52] = title;
        game.misc_words[61] = ship;
        game.misc_words[62] = cargo;
        game.misc_words[63] = location;
        game.misc_words[64] = destination;
        report_win_ship_report_top(game, system, &case.port(), &case.frame(), nation);
        NO_NUMBERS
    });
}

/// Each kind of entry, and kinds the window has no name for on either side of them.
#[test]
fn pedia_win_draw_title_matches_the_original() {
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for port_width in PORT_WIDTHS {
            for kind in [0i16, 1, 2, 3, 4, 5, 6, -1, 0x100] {
                cases.push(DrawnCase {
                    port_width,
                    numbers: [kind, 0, 0, 0, 0, 0],
                    ..window
                });
            }
        }
    }
    assert_drawn_as_the_original("PediaWin_DrawTitle", &cases, |case, game, system| {
        let window = PediaWindow {
            kind: case.numbers[0],
            ..PediaWindow::default()
        };
        pedia_win_draw_title(game, system, &case.port(), &case.frame(), &window);
        NO_NUMBERS
    });
}

/// Lists of none, one, an odd and an even number of entries, short of a page and over
/// several; every page from before the first to past the last; names with and without the
/// word for a forest after them.
#[test]
fn pedia_win_fill_list_area_matches_the_original() {
    const ENTRY_COUNTS: [i16; 7] = [0, 1, 7, 16, 17, 30, 41];
    const PAGES: [i16; 6] = [-1, 0, 1, 2, 3, 4];
    const FIRST_NAMES: [i16; 2] = [0, 61];
    const GROUPS: [i16; 2] = [0, 2];
    const FOREST_WORD: i16 = 33;
    const FOREST_FEATURE_WORD: usize = 0;

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for entry_count in ENTRY_COUNTS {
            for page in PAGES {
                for first_name in FIRST_NAMES {
                    for group in GROUPS {
                        cases.push(DrawnCase {
                            numbers: [entry_count, page, first_name, group, FOREST_WORD, 0],
                            ..window
                        });
                    }
                }
            }
        }
    }
    assert_drawn_as_the_original("PediaWin_FillListArea", &cases, |case, game, system| {
        let [entry_count, page, first_name, group, forest_word, _] = case.numbers;
        let mut entries = PediaEntries::new();
        for entry in 0..entry_count {
            let name = (entry * 7 + first_name) % STORED_TEXTS;
            pedia_win_add_string(&mut entries, name, group, entry);
        }
        entries.page = page;
        game.feature_words[FOREST_FEATURE_WORD] = forest_word;
        pedia_win_fill_list_area(game, system, &case.port(), &case.frame(), &mut entries);
        let name_length = game.display_name.iter().position(|&byte| byte == 0);
        [
            cursor_place(&entries),
            name_length.expect("the name kept ends") as i16,
        ]
    });
}

fn cursor_place(entries: &PediaEntries) -> i16 {
    let list = &entries.list;
    let mut item = list.first;
    let mut place = 0;
    while let Some(item_ref) = item {
        if list.cur == item {
            return place;
        }
        place += 1;
        item = list.item(item_ref).next;
    }
    -1
}

/// Matches `number_the_misc_words` in the oracle: misc word k names stored text
/// k % `STORED_TEXTS`, so that each report's title differs.
fn number_the_misc_words(game: &mut Game) {
    for (word, text) in game.misc_words.iter_mut().enumerate() {
        *text = word as i16 % STORED_TEXTS;
    }
}

/// Each power; rows of crosses empty, short, long and over-full; the cheat menu shown and
/// not; counts drawn over rows before and not.
///
/// Left out: rows that would draw more pictures than the calls compared.
#[test]
fn report_win_reports_religious_matches_the_original() {
    const CROSS_COUNTS: [(i16, i16); 6] = [(0, 0), (0, 12), (5, 12), (12, 12), (30, 12), (77, 90)];
    const CHEAT_MENU_SHOWN: i16 = 0x2000;

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for nation in 0..4 {
            for (crosses, crosses_needed) in CROSS_COUNTS {
                for game_flags in [0, CHEAT_MENU_SHOWN, !CHEAT_MENU_SHOWN] {
                    for draw_labels in [0, 1] {
                        cases.push(DrawnCase {
                            numbers: [nation, crosses, crosses_needed, game_flags, draw_labels, 0],
                            ..window
                        });
                    }
                }
            }
        }
    }
    assert_drawn_as_the_original(
        "ReportWin_ReportsReligious",
        &cases,
        |case, game, system| {
            use colonization_rules::nation::{CROSSES_NEEDED_OFFSET, CROSSES_OFFSET};

            let [nation, crosses, crosses_needed, game_flags, draw_labels, _] = case.numbers;
            let record = &mut game.nations[nation as usize].0;
            record[CROSSES_OFFSET..][..2].copy_from_slice(&crosses.to_le_bytes());
            record[CROSSES_NEEDED_OFFSET..][..2].copy_from_slice(&crosses_needed.to_le_bytes());
            game.header.0[HEADER_GAME_FLAGS_OFFSET..][..2]
                .copy_from_slice(&game_flags.to_le_bytes());
            game.draw_labels = draw_labels;
            number_the_misc_words(game);
            report_win_reports_religious(game, system, &case.port(), &case.frame(), nation);
            [game.draw_labels, 0]
        },
    );
}

/// Each power, and one past them, in both windows and ports of either width.
#[test]
fn report_win_econ_report3_matches_the_original() {
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for port_width in PORT_WIDTHS {
            for nation in [0i16, 1, 2, 3, 4] {
                cases.push(DrawnCase {
                    port_width,
                    numbers: [nation, 0, 0, 0, 0, 0],
                    ..window
                });
            }
        }
    }
    assert_drawn_as_the_original("ReportWin_EconReport3", &cases, |case, game, system| {
        number_the_misc_words(game);
        report_win_econ_report3(game, system, &case.port(), &case.frame(), case.numbers[0]);
        NO_NUMBERS
    });
}

/// Matches `draw_ReportWin_ReportsIndian` in `oracle/groups/window_system.c`: the tribes,
/// settlements and units an Indian report case gives, from its seed.
mod indian_report_case {
    use super::*;
    use colonization_rules::data_words::SETTLEMENT_LEVEL_COUNT;
    use colonization_rules::nation::TREATIES_OFFSET;
    use colonization_rules::settlement::{MISSION_OFFSET, OWNER_OFFSET};
    use colonization_rules::tribe::{FLAGS_OFFSET, LEVEL_OFFSET, TRIBE_COUNT};

    const MUSKETS: [i8; 6] = [0, 1, -3, 100, 127, -128];
    const HORSE_HERDS: [i8; 5] = [0, 1, 2, -1, 99];
    const ANGERS: [i16; 9] = [0, 24, 25, 49, 50, 74, 75, 200, -5];
    const MISSIONS: [i8; 6] = [0, 1, 2, 3, -1, 0x13];
    const UNIT_KINDS: [u8; 4] = [20, 22, 21, 0];
    const MUSKETS_OFFSET: usize = 7;
    const HORSE_HERDS_OFFSET: usize = 8;
    const ANGER_OFFSET: usize = 70;
    const DESTROYED: u8 = 0x80;
    const MET: u8 = 0x20;
    const FIRST_TRIBE_NATION: usize = 4;
    const GOODS_MUSKETS: usize = 15;
    const MUSKETS_NAME: i16 = 33;

    fn put_i16(bytes: &mut [u8], offset: usize, number: i16) {
        bytes[offset..][..2].copy_from_slice(&number.to_le_bytes());
    }

    pub fn set_up(game: &mut Game, numbers: [i16; 6]) {
        let [nation, known, seed, settlement_count, unit_count, other_treaty_bits] = numbers;
        let (nation, known, seed) = (nation as usize, known as u16, seed as usize);
        for tribe in 0..TRIBE_COUNT {
            let record = &mut game.tribes[tribe].0;
            record[LEVEL_OFFSET] = ((tribe + seed) % SETTLEMENT_LEVEL_COUNT) as u8;
            let is_destroyed = (known >> (tribe + 8)) & 1 != 0;
            record[FLAGS_OFFSET] = tribe as u8 | if is_destroyed { DESTROYED } else { 0 };
            record[MUSKETS_OFFSET] = MUSKETS[(tribe + seed) % 6] as u8;
            record[HORSE_HERDS_OFFSET] = HORSE_HERDS[(tribe * 3 + seed) % 5] as u8;
            put_i16(
                record,
                ANGER_OFFSET + 2 * nation,
                ANGERS[(tribe + seed) % 9],
            );
            put_i16(
                &mut game.tribe_words[tribe].0,
                0,
                ((tribe * 5 + 7) % STORED_TEXTS as usize) as i16,
            );
            game.data_tables.tribe_colours[tribe] = 0x40 + tribe as u8;
            let is_met = (known >> tribe) & 1 != 0;
            game.nations[nation].0[TREATIES_OFFSET + FIRST_TRIBE_NATION + tribe] =
                if is_met { MET } else { 0 } | (other_treaty_bits as u8 & !MET);
        }
        for (level, record) in game.data_tables.settlement_levels.iter_mut().enumerate() {
            for (word, offset) in [0, 2, 4].into_iter().enumerate() {
                put_i16(&mut record.0, offset, (level * 3 + word) as i16);
            }
        }
        game.goods_name_words[GOODS_MUSKETS] = MUSKETS_NAME;
        game.header.set_settlement_count(settlement_count);
        for settlement in 0..settlement_count as usize {
            let record = &mut game.settlements[settlement].0;
            record[OWNER_OFFSET] = (FIRST_TRIBE_NATION + (settlement * 5 + seed) % 9) as u8;
            record[MISSION_OFFSET] = MISSIONS[(settlement + seed) % 6] as u8;
        }
        game.header.set_unit_count(unit_count);
        for unit in 0..unit_count as usize {
            let record = &mut game.units.records[unit].0;
            record[OWNER_AND_FLAGS_OFFSET] =
                (FIRST_TRIBE_NATION + (unit * 3 + seed) % 9) as u8 | ((unit as u8 & 1) << 4);
            record[2] = UNIT_KINDS[(unit + seed) % 4];
        }
        number_the_misc_words(game);
    }
}

/// Each power; no tribe, every tribe, and some, met and wiped out, alone and together;
/// moods, levels, muskets and herds of each kind, negative ones among them; no
/// settlements or units, and many, some with the power's missions and some armed men; a
/// treaty's other bits clear and set. The names and levels drawn are as wide as the
/// system says, so the level is placed from each width.
///
/// Left out: power 4 and past, whose anger the case would write past the tribe's record.
#[test]
fn report_win_reports_indian_matches_the_original() {
    const KNOWN: [i16; 7] = [0, 0x00ff, -0x100, -1, 0x5a3c, 0x0081, 0x0f0f];
    const COUNTS: [(i16, i16); 3] = [(0, 0), (12, 30), (40, 60)];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for nation in 0..4 {
            for known in KNOWN {
                for seed in 0..6 {
                    let (settlements, units) = COUNTS[seed as usize % 3];
                    let other_treaty_bits = if seed % 2 == 0 { 0 } else { 0xdf };
                    cases.push(DrawnCase {
                        numbers: [nation, known, seed, settlements, units, other_treaty_bits],
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("ReportWin_ReportsIndian", &cases, |case, game, system| {
        indian_report_case::set_up(game, case.numbers);
        report_win_reports_indian(game, system, &case.port(), &case.frame(), case.numbers[0]);
        [
            game.current.settlement_requested,
            game.current.tribe_requested,
        ]
    });
}

/// Matches `oracle/groups/window_system.c`: the colonies an economy report case gives.
const ECON_COLONIES: usize = 48;
const STOCKED_GOODS: usize = 16;
const UNTOUCHED_BUTTON: i16 = 0x5a;

/// A colony as an economy report case gives it: its power and its stock of each kind of
/// goods.
#[derive(Clone, Copy)]
struct EconColony {
    power: u8,
    stock: [i16; STOCKED_GOODS],
}

struct EconReportCase {
    drawn: DrawnCase,
    colonies: [EconColony; ECON_COLONIES],
}

impl DrawnCaseWithMore for EconReportCase {
    fn drawn(&self) -> &DrawnCase {
        &self.drawn
    }

    fn more_input(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for colony in &self.colonies {
            bytes.push(colony.power);
            bytes.extend(colony.stock.iter().flat_map(|amount| amount.to_le_bytes()));
        }
        bytes
    }
}

/// A stock of no digits' worth, of one, two, three and four or five digits, or below
/// nought.
fn drawn_stock(dice: &mut Dice) -> i16 {
    match dice.roll(6) {
        0 => 0,
        1 => 1 + dice.roll(9) as i16,
        2 => 10 + dice.roll(90) as i16,
        3 => 100 + dice.roll(900) as i16,
        4 => 1000 + dice.roll(31_000) as i16,
        _ => -(1 + dice.roll(2000) as i16),
    }
}

/// Colonies of which those up to `of_the_power` belong to `power` when `all_the_power`,
/// and otherwise each belongs to it one time in two.
fn drawn_econ_colonies(
    dice: &mut Dice,
    power: u8,
    all_the_power: bool,
) -> [EconColony; ECON_COLONIES] {
    std::array::from_fn(|_| {
        let is_the_power = all_the_power || dice.one_in(2);
        EconColony {
            power: if is_the_power {
                power
            } else {
                (power + 1 + dice.roll(4) as u8) % 5
            },
            stock: std::array::from_fn(|_| drawn_stock(dice)),
        }
    })
}

/// Draws an economy report case with the port: the report as it ends, the calls made,
/// and the page and buttons as the oracle's runner gives them.
fn draw_econ_report2(
    case: &EconReportCase,
    game: &mut Game,
    system: &mut NotingSystem,
) -> [i16; 2] {
    use colonization_rules::colony::{NAME_OFFSET, NATION_OFFSET, STOCK_OFFSET};
    const HEADER_COLONY_COUNT_OFFSET: usize = 30;

    for (number, (record, given)) in game.colonies.iter_mut().zip(&case.colonies).enumerate() {
        let colony = &mut record.0;
        colony.fill(0);
        colony[NAME_OFFSET] = b'a' + (number % 26) as u8;
        colony[NAME_OFFSET + 1] = b'A' + (number / 26) as u8;
        colony[NATION_OFFSET] = given.power;
        for (goods, amount) in given.stock.iter().enumerate() {
            colony[STOCK_OFFSET + 2 * goods..][..2].copy_from_slice(&amount.to_le_bytes());
        }
    }
    number_the_misc_words(game);
    let [power, page, colony_count, previous_window, next_window, _] = case.drawn.numbers;
    game.header.0[HEADER_COLONY_COUNT_OFFSET..][..2].copy_from_slice(&colony_count.to_le_bytes());
    let mut report = ReportWindow {
        page,
        previous: Button {
            system_window: previous_window,
            enabled: UNTOUCHED_BUTTON,
            ..Button::default()
        },
        next: Button {
            system_window: next_window,
            enabled: UNTOUCHED_BUTTON,
            ..Button::default()
        },
        ..ReportWindow::default()
    };
    let drawn = &case.drawn;
    report_win_econ_report2(
        game,
        system,
        &drawn.port(),
        &drawn.frame(),
        &mut report,
        power,
    );
    let buttons = (report.previous.enabled & 0xff) | (report.next.enabled & 0xff) << 8;
    [report.page, buttons]
}

/// Each power; no colonies, one, a page's worth and the counts either side of one and two
/// pages, all the power's or mixed with others'; each page from the main report's to one
/// past the last; stocks of every number of digits and below nought. Each case is
/// compared a stretch of calls at a time, until a stretch the port leaves short.
///
/// Left out: a power given with more than a byte, which the original compares by its low
/// byte alone and makes current whole.
#[test]
fn report_win_econ_report2_matches_the_original() {
    const COLONY_COUNTS: [i16; 10] = [0, 1, 5, 17, 18, 19, 34, 35, 36, 48];
    const PAGES: [i16; 4] = [0, 1, 2, 3];

    let mut dice = Dice(0xec02);
    let mut cases = Vec::new();
    for (count_number, colony_count) in COLONY_COUNTS.into_iter().enumerate() {
        for page in PAGES {
            for all_the_power in [true, false] {
                let window = drawn_windows()[count_number % 2];
                let power = dice.roll(4) as i16;
                let mut case = EconReportCase {
                    drawn: DrawnCase {
                        numbers: [power, page, colony_count, 0x31, 0x47, 0],
                        ..window
                    },
                    colonies: drawn_econ_colonies(&mut dice, power as u8, all_the_power),
                };
                let mut game = case.drawn.game();
                let mut system = case.drawn.system();
                draw_econ_report2(&case, &mut game, &mut system);
                let calls_made = system.calls.len();
                for first_call_noted in (0..=calls_made).step_by(NOTED_CALLS) {
                    case.drawn.more[0] = first_call_noted as i16;
                    cases.push(EconReportCase {
                        drawn: case.drawn,
                        colonies: case.colonies,
                    });
                }
            }
        }
    }
    assert_drawn_with_more_as_the_original(
        "ReportWin_EconReport2",
        &cases,
        |case, game, system| {
            let numbers = draw_econ_report2(case, game, system);
            let first_call_noted = (case.drawn.more[0] as usize).min(system.calls.len());
            system.calls.drain(..first_call_noted);
            system.calls.truncate(NOTED_CALLS);
            (numbers, Vec::new())
        },
    );
}

/// Matches `oracle/groups/window_system.c`: how much of an object that holds something
/// the system made a case gives.
const OBJECT_BYTES: usize = 4;

/// A case of making or letting go of such an object: its bytes before, the kind and the
/// height of a font asked for, and what the system answers.
struct ObjectCase {
    before: [u8; OBJECT_BYTES],
    kind: i16,
    height: i16,
    answer: u32,
}

/// Objects holding nothing, something, and a handle with its high bit set; fonts of a
/// kind and height that are nought and that are not; answers with each half nought and
/// not.
fn object_cases() -> Vec<ObjectCase> {
    const BEFORE: [[u8; OBJECT_BYTES]; 5] = [
        [0; OBJECT_BYTES],
        [0x5a; OBJECT_BYTES],
        [0x34, 0x12, 0x78, 0x56],
        [0, 0, 9, 0],
        [0x01, 0x80, 0xff, 0xff],
    ];
    const ASKED: [(i16, i16); 3] = [(0, 0), (3, 14), (-1, 0x7fff)];
    const ANSWERS: [u32; 3] = [0, 0x000c_0123, 0xfff1_8001];

    let mut cases = Vec::new();
    for before in BEFORE {
        for (kind, height) in ASKED {
            for answer in ANSWERS {
                cases.push(ObjectCase {
                    before,
                    kind,
                    height,
                    answer,
                });
            }
        }
    }
    cases
}

/// Compares what `make_or_unmake` leaves in an object and has the system do with the
/// original routine, for each case: the object's bytes go in and come out as `bytes_of`
/// and `object_of` say.
fn assert_object_matches<Object>(
    routine: &str,
    object_of: impl Fn(&[u8; OBJECT_BYTES]) -> Object,
    bytes_of: impl Fn(&Object, &mut [u8; OBJECT_BYTES]),
    make_or_unmake: impl Fn(&mut NotingSystem, &mut Object, &ObjectCase),
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in object_cases() {
        oracle_input.extend(case.before);
        oracle_input.extend(case.kind.to_le_bytes());
        oracle_input.extend(case.height.to_le_bytes());
        oracle_input.extend(case.answer.to_le_bytes());
        let mut system = noting_system(case.answer);
        let mut object = object_of(&case.before);
        make_or_unmake(&mut system, &mut object, &case);
        let mut after = case.before;
        bytes_of(&object, &mut after);
        ported_results.extend(after);
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

fn halves_of(bytes: &[u8; OBJECT_BYTES]) -> (i16, i16) {
    (
        i16::from_le_bytes([bytes[0], bytes[1]]),
        i16::from_le_bytes([bytes[2], bytes[3]]),
    )
}

fn put_halves(bytes: &mut [u8; OBJECT_BYTES], first: i16, second: i16) {
    bytes[..2].copy_from_slice(&first.to_le_bytes());
    bytes[2..].copy_from_slice(&second.to_le_bytes());
}

fn font_of(bytes: &[u8; OBJECT_BYTES]) -> Font {
    let (handle, height) = halves_of(bytes);
    Font { handle, height }
}

fn font_bytes(font: &Font, bytes: &mut [u8; OBJECT_BYTES]) {
    put_halves(bytes, font.handle, font.height);
}

fn cursor_of(bytes: &[u8; OBJECT_BYTES]) -> Cursor {
    let (handle, id) = halves_of(bytes);
    Cursor { handle, id }
}

fn cursor_bytes(cursor: &Cursor, bytes: &mut [u8; OBJECT_BYTES]) {
    put_halves(bytes, cursor.handle, cursor.id);
}

fn menu_of(bytes: &[u8; OBJECT_BYTES]) -> Menu {
    Menu {
        handle: halves_of(bytes).0,
    }
}

fn menu_bytes(menu: &Menu, bytes: &mut [u8; OBJECT_BYTES]) {
    bytes[..2].copy_from_slice(&menu.handle.to_le_bytes());
}

#[test]
fn each_font_object_is_made_and_let_go_of_as_in_the_original() {
    assert_object_matches("Font_ctor_1008_d478", font_of, font_bytes, |_, font, _| {
        font_ctor_1008_d478(font)
    });
    assert_object_matches(
        "Font_ctor_1008_d9c4",
        font_of,
        font_bytes,
        |system, font, case| font_ctor_1008_d9c4(system, font, case.kind, case.height),
    );
    assert_object_matches(
        "Font_dtor_1008_d4b5",
        font_of,
        font_bytes,
        |system, font, _| font_dtor_1008_d4b5(system, font),
    );
    assert_object_matches("Font_ctor_1060_a8b0", font_of, font_bytes, |_, font, _| {
        font_ctor_1060_a8b0(font)
    });
    assert_object_matches("Font_ctor_1068_dd36", font_of, font_bytes, |_, font, _| {
        font_ctor_1068_dd36(font)
    });
    assert_object_matches(
        "Font_ctor_1050_7f9b",
        font_of,
        font_bytes,
        |system, font, case| font_ctor_1050_7f9b(system, font, case.kind, case.height),
    );
    assert_object_matches(
        "Font_dtor_1050_7ff9",
        font_of,
        font_bytes,
        |system, font, _| font_dtor_1050_7ff9(system, font),
    );
    assert_object_matches(
        "Font_dtor_1060_a8ed",
        font_of,
        font_bytes,
        |system, font, _| font_dtor_1060_a8ed(system, font),
    );
    assert_object_matches(
        "Font_dtor_1068_dd73",
        font_of,
        font_bytes,
        |system, font, _| font_dtor_1068_dd73(system, font),
    );
    assert_object_matches(
        "game_font_set_1008_cfe5",
        font_of,
        font_bytes,
        |system, font, case| game_font_set_1008_cfe5(system, font, case.kind, case.height),
    );
}

#[test]
fn each_pointer_object_is_made_and_let_go_of_as_in_the_original() {
    assert_object_matches(
        "CursorClass_ctor",
        cursor_of,
        cursor_bytes,
        |_, cursor, _| cursor_class_ctor(cursor),
    );
    assert_object_matches(
        "CursorClass_dtor",
        cursor_of,
        cursor_bytes,
        |system, cursor, _| cursor_class_dtor(system, cursor),
    );
}

#[test]
fn each_menu_object_is_made_and_let_go_of_as_in_the_original() {
    assert_object_matches("MenuClass_ctor", menu_of, menu_bytes, |_, menu, _| {
        menu_class_ctor(menu)
    });
    assert_object_matches("MenuClass_dtor", menu_of, menu_bytes, |system, menu, _| {
        menu_class_dtor(system, menu)
    });
}

/// Three colours that differ, one of more than a byte; each thing asked for, alone,
/// together and not at all, as one and as other numbers that are not nought.
#[test]
fn popup_do_colors_matches_the_original() {
    const COLORS: [[i16; 3]; 2] = [[0x11, 0x22, 0x33], [0x1fe, -1, 0]];
    const ASKED: [i16; 3] = [0, 1, -0x100];

    let mut cases = Vec::new();
    for [text, alternate, highlight] in COLORS {
        for wants_alternate in ASKED {
            for wants_highlight in ASKED {
                cases.push(DrawnCase {
                    numbers: [
                        text,
                        alternate,
                        highlight,
                        wants_alternate,
                        wants_highlight,
                        0,
                    ],
                    ..DrawnCase::PLAIN
                });
            }
        }
    }
    assert_drawn_as_the_original("Popup_do_colors", &cases, |case, _game, system| {
        let [text_color, alternate_color, highlight_color, wants_alternate, wants_highlight, _] =
            case.numbers;
        let popup = Popup {
            text_color,
            alternate_color,
            highlight_color,
            ..Popup::default()
        };
        popup_do_colors(system, &popup, wants_alternate, wants_highlight);
        NO_NUMBERS
    });
}

/// A desktop of the width a case gives, as the oracle's runner makes it.
fn desktop_of_width(width: i16) -> Rect {
    Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: 100,
    }
}

/// Desktops narrower than the widest small one, as wide, and wider.
const DESKTOP_WIDTHS: [i16; 4] = [640, 641, 320, 1024];
const INFO_PLACES: [(i16, i16); 2] = [(41, 77), (-5, -30)];

/// Every kind of terrain and a lake, on each width of desktop, at two places.
///
/// Left out: kinds past the table of terrain, which `say_terrain` refuses.
#[test]
fn info_terrain_matches_the_original() {
    const TERRAIN_KINDS: i16 = 29;
    const LAKE_WORD: i16 = 40;
    const FOREST_WORD: i16 = 41;

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for kind in (0..TERRAIN_KINDS).chain([-1, -200]) {
            for desktop_width in DESKTOP_WIDTHS {
                for (x, y) in INFO_PLACES {
                    cases.push(DrawnCase {
                        numbers: [kind, x, y, LAKE_WORD, FOREST_WORD, desktop_width],
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("InfoTerrain", &cases, |case, game, system| {
        let [kind, x, mut y, lake_word, forest_word, desktop_width] = case.numbers;
        for (terrain, facts) in game.terrain_facts.iter_mut().enumerate() {
            facts.0[..2].copy_from_slice(&(terrain as i16).to_le_bytes());
        }
        game.misc_words[40] = lake_word;
        game.feature_words[0] = forest_word;
        system.desktop = desktop_of_width(desktop_width);
        info_terrain(game, system, &case.port(), kind, x, &mut y);
        [y, 0]
    });
}

/// Each feature that has a name, on each width of desktop, at two places.
///
/// Left out: features that have no name, which the port refuses; the test after this
/// one shows it.
#[test]
fn info_terrain2_matches_the_original() {
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for feature in 0..5i16 {
            for desktop_width in DESKTOP_WIDTHS {
                for (x, y) in INFO_PLACES {
                    cases.push(DrawnCase {
                        numbers: [feature, x, y, 7 + feature * 11, 0, desktop_width],
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("InfoTerrain2", &cases, |case, game, system| {
        let [feature, x, mut y, name, _, desktop_width] = case.numbers;
        game.feature_words[feature as usize] = name;
        system.desktop = desktop_of_width(desktop_width);
        info_terrain2(game, system, &case.port(), feature, x, &mut y);
        [y, 0]
    });
}

#[test]
#[should_panic(expected = "InfoTerrain2 is asked for feature 5 of the 5 that have names")]
fn a_feature_without_a_name_is_refused() {
    let case = DrawnCase::PLAIN;
    info_terrain2(&case.game(), &mut case.system(), &case.port(), 5, 0, &mut 0);
}

/// Every box, while the mouse chooses in each family and in none; boxes whose width and
/// height divide evenly and not, and one with its edges the wrong way round, whose
/// negative width and height the original halves and thirds towards nought.
///
/// Left out: a box the dialog does not have, which the port refuses; the test after this
/// one shows it.
#[test]
fn customize_draw_box_text_matches_the_original() {
    const BOXES: [[i16; 4]; 3] = [[13, 29, 601, 417], [0, 0, 101, 50], [90, 70, 33, 6]];
    const UNTOUCHED: i16 = 0x5a5a;
    const UNTOUCHED_BOX: Rect = Rect {
        left: UNTOUCHED,
        top: UNTOUCHED,
        right: UNTOUCHED,
        bottom: UNTOUCHED,
    };

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for inside in BOXES {
            for box_number in 0..12i16 {
                for chosen_family in [0i16, 1, 2, 3, -1, 4] {
                    cases.push(DrawnCase {
                        inside,
                        numbers: [box_number, chosen_family, 0, 0, 0, 0],
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("Customize_DrawBoxText", &cases, |case, game, system| {
        let [box_number, chosen_family, ..] = case.numbers;
        let mut boxes = [UNTOUCHED_BOX; CUSTOMIZE_BOX_COUNT];
        boxes[box_number as usize] = case.frame().rect;
        customize_draw_box_text(
            game,
            system,
            &case.port(),
            &boxes,
            chosen_family,
            box_number,
        );
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "Customize_DrawBoxText is asked for box 12 of the 12")]
fn a_box_the_dialog_does_not_have_is_refused() {
    let case = DrawnCase::PLAIN;
    let boxes = [case.frame().rect; CUSTOMIZE_BOX_COUNT];
    customize_draw_box_text(
        &mut case.game(),
        &mut case.system(),
        &case.port(),
        &boxes,
        0,
        12,
    );
}

/// Games with the cheat menu and without, with every other flag set and with none; a
/// main window with a menu and one without; two handles of the menus.
#[test]
fn start_cheat_matches_the_original() {
    const CHEAT_MENU_FLAG: i16 = 0x2000;
    const GAME_FLAGS_OFFSET: usize = 2;

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for flags in [0, CHEAT_MENU_FLAG, !CHEAT_MENU_FLAG, -1] {
            for menu_handle in [0x44i16, -2] {
                for has_menu in [0i16, 1] {
                    cases.push(DrawnCase {
                        numbers: [flags, menu_handle, has_menu, 0, 0, 0],
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("StartCheat", &cases, |case, game, system| {
        let [flags, menu_handle, has_menu, ..] = case.numbers;
        game.header.0[GAME_FLAGS_OFFSET..GAME_FLAGS_OFFSET + 2]
            .copy_from_slice(&flags.to_le_bytes());
        game.main_window = case.screen();
        let main_event_window = EventWindow {
            menu: if has_menu != 0 {
                FarPointer(0x1108_0002)
            } else {
                FarPointer::NONE
            },
            ..EventWindow::NOT_RUNNING
        };
        let menu_owner = Menu {
            handle: menu_handle,
        };
        start_cheat(game, system, &menu_owner, &main_event_window);
        let flags_afterwards = i16::from_le_bytes([
            game.header.0[GAME_FLAGS_OFFSET],
            game.header.0[GAME_FLAGS_OFFSET + 1],
        ]);
        [flags_afterwards, 0]
    });
}

/// Every combination of the parts, with bits beside them set and not.
const PICTURE_PARTS: [i16; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, -1];
const PICTURE_PLACES: [(i16, i16); 3] = [(0, 0), (41, 77), (-5, -9)];

fn picture_cases() -> Vec<DrawnCase> {
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for picture in [0i16, 0x38, 0x83] {
            for (x, y) in PICTURE_PLACES {
                for parts in PICTURE_PARTS {
                    cases.push(DrawnCase {
                        numbers: [picture, x, y, parts, 0, 0],
                        ..window
                    });
                }
            }
        }
    }
    cases
}

/// The first, the last and another picture, at three places, with every combination of
/// the parts, in windows that fill their boxes with different colours.
#[test]
fn draw_sprite_with_shadow_matches_the_original() {
    assert_drawn_as_the_original(
        "draw_sprite_with_shadow",
        &picture_cases(),
        |case, game, system| {
            let [picture, x, y, parts, ..] = case.numbers;
            let sprite = game.icon_sprites[picture as usize];
            draw_sprite_with_shadow(game, system, &case.port(), &sprite, x, y, parts);
            NO_NUMBERS
        },
    );
}

/// The cases of `draw_sprite_with_shadow`.
///
/// Left out: a picture past the row pictures, which the port refuses; the test after this
/// one shows it.
#[test]
fn piece_icon_draw_matches_the_original() {
    assert_drawn_as_the_original("PieceIconDraw", &picture_cases(), |case, game, system| {
        let [picture, x, y, parts, ..] = case.numbers;
        piece_icon_draw(game, system, &case.port(), picture, x, y, parts);
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "PieceIconDraw draws picture 132 of the row pictures")]
fn a_picture_past_the_row_pictures_is_refused() {
    let case = DrawnCase::PLAIN;
    piece_icon_draw(
        &case.game(),
        &mut case.system(),
        &case.port(),
        0x84,
        0,
        0,
        3,
    );
}

/// Places in a row, the last place of a row, places past it that inset the next row and
/// that do not, the last row, and rows past the grid, where nothing is drawn.
#[test]
fn pop_guy_matches_the_original() {
    const ACROSS: [i16; 8] = [0, 0x20, 0x228, 0x237, 0x238, 0x23c, 0x240, -40];
    const DOWN: [i16; 6] = [0, 0x30, 0x100, 0x110, 0x120, -16];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for across in ACROSS {
            for down in DOWN {
                cases.push(DrawnCase {
                    numbers: [across, down, 0x45, 0, 0, 0],
                    ..window
                });
            }
        }
    }
    assert_drawn_as_the_original("PopGuy", &cases, |case, game, system| {
        let [across, down, picture, ..] = case.numbers;
        game.icon_grid = IconGrid { x: across, y: down };
        pop_guy(game, system, &case.port(), &case.frame().rect, picture);
        [game.icon_grid.x, game.icon_grid.y]
    });
}

/// Rows of nothing, of one and of several; as many drawn as laid out, fewer and more;
/// none, some and all marked; spans that leave room, that fit exactly and that force the
/// pictures a pixel apart and then halved; with a wider span and without; each style;
/// with counts drawn and not.
///
/// Left out: spans narrower than a picture, where `ComputeIconRow` never ends (B65);
/// rows whose halved count of pictures asked for is nought or less while their room is
/// spread (B67, and what only 16-bit counts end), the first of which the test after this
/// one shows the port refuses; and rows of more calls than a case compares.
#[test]
fn draw_icon_row_matches_the_original() {
    const PICTURE: i16 = 0x17;
    const COUNTS: [(i16, i16); 9] = [
        (0, 3),
        (3, 0),
        (1, 1),
        (2, 2),
        (5, 5),
        (5, 3),
        (4, 7),
        (9, 9),
        (16, 16),
    ];
    const MARKED: [i16; 3] = [0, 1, 3];
    const SPANS: [(i16, i16); 5] = [(200, 0), (40, 0), (12, 0), (15, 0), (40, 90)];
    const STYLES: [i16; 4] = [0, 1, 2, 3];

    let mut cases = Vec::new();
    for (shown, counted) in COUNTS {
        for marked in MARKED {
            for (span, wider_span) in SPANS {
                for style in STYLES {
                    for draw_labels in [0i16, 1] {
                        cases.push(DrawnCase {
                            numbers: [PICTURE, shown, counted, 41, 77, span],
                            more: [wider_span, marked, style, draw_labels, 0, 0, 0, 0, 0, 0],
                            ..DrawnCase::PLAIN
                        });
                    }
                }
            }
        }
    }
    assert_drawn_as_the_original("DrawIconRow", &cases, |case, game, system| {
        let [picture, shown, counted, x, y, span] = case.numbers;
        let [wider_span, marked, style, draw_labels, ..] = case.more;
        game.draw_labels = draw_labels;
        let place = IconRowPlace {
            span,
            wider_span,
            style,
        };
        draw_icon_row(
            game,
            system,
            &case.port(),
            picture,
            shown,
            counted,
            (x, y),
            place,
            marked,
        );
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "DrawIconRow never ends: a count of 0 never gets below 0")]
fn a_row_whose_room_is_handed_out_for_ever_is_refused() {
    const PICTURE_SIX_WIDE: i16 = 0;
    let case = DrawnCase::PLAIN;
    let place = IconRowPlace {
        span: 6,
        wider_span: 0,
        style: 1,
    };
    draw_icon_row(
        &case.game(),
        &mut case.system(),
        &case.port(),
        PICTURE_SIX_WIDE,
        3,
        4,
        (0, 0),
        place,
        0,
    );
}

const SHORTFALL: i16 = -0x8000;
const REPLACED: i16 = 0x4000;

/// Rows of no stack, one, two and three; stacks of one picture and of several, with none,
/// some and all marked; a shortfall, a stack whose unmarked are replaced, and one that is
/// both; a stack of twelve, which is always counted; room that fits, room that closes the
/// gaps, room that narrows the pictures' places and room that thins the stacks; with
/// counts drawn and not.
///
/// Left out: more stacks than a row holds and pictures past the row pictures, which the
/// port refuses; and rows of more calls than a case compares.
#[test]
fn draw_multi_icon_row_matches_the_original() {
    const ROWS: [&[[i16; 3]]; 10] = [
        &[],
        &[[3, 1, 0]],
        &[[3, 4, 1]],
        &[[3, 4, 4], [9, 2, 0]],
        &[[3 | SHORTFALL, 3, 1]],
        &[[3 | REPLACED, 4, 1]],
        &[[3 | REPLACED | SHORTFALL, 3, 2], [5, 1, 1]],
        &[[2, 12, 5]],
        &[[1, 2, 1], [4, 3, 0], [6, 2, 2]],
        &[[8, 0, 0], [8, 1, 3]],
    ];
    const ROOM_AND_GAP: [(i16, i16); 6] = [(300, 4), (40, 6), (16, 3), (9, 2), (0, 0), (-20, 1)];

    let mut cases = Vec::new();
    for row in ROWS {
        for (available, gap) in ROOM_AND_GAP {
            for draw_labels in [0i16, 1] {
                let mut more = [0; 10];
                more[0] = row.len() as i16;
                for (stack, entry) in row.iter().enumerate() {
                    more[1 + 3 * stack..4 + 3 * stack].copy_from_slice(entry);
                }
                cases.push(DrawnCase {
                    numbers: [41, 77, available, gap, draw_labels, 0],
                    more,
                    ..DrawnCase::PLAIN
                });
            }
        }
    }
    assert_drawn_as_the_original("DrawMultiIconRow", &cases, |case, game, system| {
        let [x, y, available, gap, draw_labels, _] = case.numbers;
        game.draw_labels = draw_labels;
        game.production_row.entry_count = case.more[0];
        for stack in 0..3 {
            game.production_row.kinds[stack] = case.more[1 + 3 * stack] as u16;
            game.production_row.counts[stack] = case.more[2 + 3 * stack];
            game.production_row.marked_counts[stack] = case.more[3 + 3 * stack];
        }
        draw_multi_icon_row(game, system, &case.port(), x, y, available, gap);
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "DrawMultiIconRow reads 10 entries of a row that holds 9")]
fn a_row_of_more_stacks_than_it_holds_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    game.production_row.entry_count = 10;
    draw_multi_icon_row(&game, &mut case.system(), &case.port(), 0, 0, 100, 2);
}

/// Matches the oracle's `PICTURE_SURFACE_MARK`.
const PICTURE_SURFACE_MARK: u32 = 0x1111_0000;

fn picture_port_of(case: &DrawnCase) -> Port {
    Port {
        window: WindowRef(case.surface ^ PICTURE_SURFACE_MARK),
        ..Port::default()
    }
}

/// Each power's Europe, shown at once and not, with whether as one and as another number
/// that is not nought; prices that rise from one, that begin below nought with spreads that
/// bring what is asked below nought, that pass what a signed byte holds, and that are all
/// nought; and boycotts of no goods, of some, of all, and of all but the first and last.
///
/// Left out: powers outside the European ones, whose prices lie outside the nation table,
/// which the port refuses.
#[test]
fn europe_win_draw_market_matches_the_original() {
    const NATION_PRICES_OFFSET: usize = 76;
    const NATION_BOYCOTT_OFFSET: usize = 32;
    const GOODS_SPREAD_OFFSET: usize = 4;
    const MARKETS: [[i16; 4]; 4] = [
        [1, 1, 0, 0],
        [-3, 1, -2, 0x8421u16 as i16],
        [100, 7, 1, -1],
        [0, 0, -1, 0x7ffe],
    ];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for nation in 0..4 {
            for shown_at_once in [0, 1, -0x100] {
                for [first_price, price_step, first_spread, boycotted] in MARKETS {
                    let mut more = [0; 10];
                    more[..4].copy_from_slice(&[first_price, price_step, first_spread, boycotted]);
                    cases.push(DrawnCase {
                        numbers: [nation, shown_at_once, 0, 0, 0, 0],
                        more,
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("EuropeWin_DrawMarket", &cases, |case, game, system| {
        let [nation, shown_at_once, ..] = case.numbers;
        let [first_price, price_step, first_spread, boycotted, ..] = case.more;
        let nation_bytes = &mut game.nations[nation as usize].0;
        for goods in 0..16 {
            nation_bytes[NATION_PRICES_OFFSET + goods] =
                (first_price + goods as i16 * price_step) as u8;
            game.goods_trade[goods].0[GOODS_SPREAD_OFFSET] = (first_spread + goods as i16) as u8;
        }
        nation_bytes[NATION_BOYCOTT_OFFSET..NATION_BOYCOTT_OFFSET + 2]
            .copy_from_slice(&boycotted.to_le_bytes());
        let port = case.port();
        let picture = picture_port_of(case);
        let frame = case.frame();
        let europe_screen = ScreenPicture {
            window_port: &port,
            picture: &picture,
            shown_at: &frame.rect,
        };
        let window = EuropeWindow { nation };
        europe_win_draw_market(
            game,
            system,
            &europe_screen,
            &case.screen(),
            &window,
            shown_at_once != 0,
        );
        NO_NUMBERS
    });
}

/// A frame that ends at the last place across that sixteen bits hold.
const FRAME_AT_THE_FAR_RIGHT: [i16; 4] = [0x7000, 0, 0x7fff, 50];

/// Areas inside the frame, past its right and bottom edges, beginning past them, with no
/// width, with a height below nought, and beginning left of and above the frame; in two
/// frames, and in one that ends at the last place across.
///
/// Left out: an area that lands past what sixteen bits hold. There the oracle's wider
/// numbers find where it lands empty, while in sixteen bits it is as wide as the area, so
/// that the routine's two tests for emptiness always agree.
#[test]
fn map_win_update_terrain_matches_the_original() {
    const AREAS: [[i16; 4]; 8] = [
        [0, 0, 10, 10],
        [5, 7, 1000, 1000],
        [600, 0, 10, 10],
        [0, 400, 5, 5],
        [3, 4, 0, 5],
        [3, 4, 5, -2],
        [-20, -30, 10, 10],
        [0xf00, 1, 0x200, 9],
    ];
    let far_right = DrawnCase {
        inside: FRAME_AT_THE_FAR_RIGHT,
        ..DrawnCase::PLAIN
    };

    let mut cases = Vec::new();
    for window in drawn_windows().into_iter().chain([far_right]) {
        for [x, y, width, height] in AREAS {
            cases.push(DrawnCase {
                numbers: [x, y, width, height, 0, 0],
                ..window
            });
        }
    }
    assert_drawn_as_the_original("MapWin_UpdateTerrain", &cases, |case, game, system| {
        let [x, y, width, height, ..] = case.numbers;
        game.map_drawing.port = picture_port_of(case);
        map_win_update_terrain(
            game,
            system,
            &case.port(),
            &case.frame(),
            x,
            y,
            width,
            height,
        );
        NO_NUMBERS
    });
}

/// Two frames with room, one with no width, one whose right edge is left of its left, one
/// with no height, and one that ends at the last place across.
#[test]
fn map_win_update_terrain_all_matches_the_original() {
    const FRAMES: [[i16; 4]; 4] = [
        [5, 5, 5, 50],
        [10, 10, 3, 50],
        [10, 10, 30, 10],
        FRAME_AT_THE_FAR_RIGHT,
    ];

    let mut cases = drawn_windows().to_vec();
    for inside in FRAMES {
        cases.push(DrawnCase {
            inside,
            ..DrawnCase::PLAIN
        });
    }
    assert_drawn_as_the_original("MapWin_UpdateTerrain_all", &cases, |case, game, system| {
        game.map_drawing.port = picture_port_of(case);
        map_win_update_terrain_all(game, system, &case.port(), &case.frame());
        NO_NUMBERS
    });
}

/// As for `MapWin_UpdateTerrain_all`, with the game's own map window as the window.
#[test]
fn update_terrain_matches_the_original() {
    const FRAMES: [[i16; 4]; 4] = [
        [5, 5, 5, 50],
        [10, 10, 3, 50],
        [10, 10, 30, 10],
        FRAME_AT_THE_FAR_RIGHT,
    ];

    let mut cases = drawn_windows().to_vec();
    for inside in FRAMES {
        cases.push(DrawnCase {
            inside,
            ..DrawnCase::PLAIN
        });
    }
    assert_drawn_as_the_original("UpdateTerrain", &cases, |case, game, system| {
        game.map_drawing.port = picture_port_of(case);
        game.map_window.port = case.port();
        game.map_window.child = case.frame();
        update_terrain(game, system);
        NO_NUMBERS
    });
}

/// Each zoom the map window takes, the one at which a square has no size and one past the
/// most zoomed in; squares at, right of and below, and left of and above the first one
/// shown, and one far from it.
///
/// Left out: zooms whose square size passes sixteen bits before it is divided, where the
/// oracle's wider numbers divide another number.
#[test]
fn map_win_draw_cursor_matches_the_original() {
    const SQUARES: [[i16; 4]; 4] = [[0, 0, 0, 0], [5, 9, 2, 3], [2, 3, 5, 9], [300, 200, 0, 1]];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for [column, row, first_column, first_row] in SQUARES {
            for zoom in (-4..=4).chain([-8, 9]) {
                cases.push(DrawnCase {
                    numbers: [column, row, first_column, first_row, zoom, 0],
                    ..window
                });
            }
        }
    }
    assert_drawn_as_the_original("MapWin_DrawCursor", &cases, |case, game, system| {
        let [column, row, first_column, first_row, zoom, _] = case.numbers;
        game.view.first_column = first_column;
        game.view.first_row = first_row;
        let map_window = MapWindow {
            zoom,
            ..MapWindow::default()
        };
        map_win_draw_cursor(
            game,
            system,
            &case.port(),
            &case.frame(),
            &map_window,
            column,
            row,
        );
        NO_NUMBERS
    });
}

/// Matches `oracle/groups/window_system.c`.
const PIECE_PICTURE: i16 = 0x930;

/// Every pair of parts, with the flags beside them that the routine does not read, at
/// places across and down the frame and past it, at every zoom.
#[test]
fn map_win_piece_icon_draw_matches_the_original() {
    const PLACES: [[i16; 2]; 4] = [[0, 0], [17, 33], [-5, 300], [0x7ff0, -0x7ff0]];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for [x, y] in PLACES {
            for parts in (0..0x20).chain([-1, 0x7ff6]) {
                for zoom in [-4, -1, 0, 3, 4, 9] {
                    cases.push(DrawnCase {
                        numbers: [x, y, parts, zoom, 0, 0],
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("MapWin_PieceIconDraw", &cases, |case, game, system| {
        let [x, y, parts, zoom, ..] = case.numbers;
        let map_window = MapWindow {
            zoom,
            ..MapWindow::default()
        };
        let mut piece = [Sprite::EMPTY];
        number_pictures(&mut piece, PIECE_PICTURE);
        map_win_piece_icon_draw(
            game,
            system,
            &case.port(),
            &case.frame(),
            &map_window,
            &piece[0],
            x,
            y,
            parts,
        );
        NO_NUMBERS
    });
}

/// As for `MapWin_PieceIconDraw`, on the game's map window.
#[test]
fn map_draw_unit_marks_matches_the_original() {
    const PLACES: [[i16; 2]; 3] = [[0, 0], [17, 33], [-5, 300]];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for [x, y] in PLACES {
            for parts in (0..0x10).chain([-1]) {
                for zoom in [-4, 0, 3] {
                    cases.push(DrawnCase {
                        numbers: [x, y, parts, zoom, 0, 0],
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("map_draw_unit_marks", &cases, |case, game, system| {
        let [x, y, parts, zoom, ..] = case.numbers;
        game.map_window.port = case.port();
        game.map_window.child = case.frame();
        game.map_window.map.zoom = zoom;
        let mut piece = [Sprite::EMPTY];
        number_pictures(&mut piece, PIECE_PICTURE);
        map_draw_unit_marks(game, system, &piece[0], x, y, parts);
        NO_NUMBERS
    });
}

const SPECIALTY_EXPERT_NAME_OFFSET: usize = 2;
const MISC_FISH: usize = 177;
const MISC_WITH: usize = 178;

/// A game whose goods and experts are named as the oracle's runner names them.
fn game_with_named_goods(case: &DrawnCase) -> Game {
    let mut game = case.game();
    for (number, name) in game.goods_name_words.iter_mut().enumerate() {
        *name = number as i16;
    }
    let goods_names = game.goods_name_words.len() as i16;
    for (number, specialty) in game.specialties.iter_mut().enumerate() {
        let expert_name = goods_names + number as i16;
        specialty.0[SPECIALTY_EXPERT_NAME_OFFSET..SPECIALTY_EXPERT_NAME_OFFSET + 2]
            .copy_from_slice(&expert_name.to_le_bytes());
    }
    game
}

/// The line about fish, asked for by two numbers below nought; the first, a middle and the
/// last kind of goods and the last that has a name; no expert, by two numbers below
/// nought, and the first, a middle and the last speciality; lines at, below and above the
/// frame's top; and two pairs of words for "fish" and "with".
///
/// Left out: goods past those that have names and specialities past the table's last,
/// which the port refuses.
#[test]
fn pedia_win_cargo_line_matches_the_original() {
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for goods in [-1i16, -5, 0, 1, 15, 19] {
            for specialty in [-1i16, -7, 0, 8, 27] {
                for down in [0i16, 40, -3] {
                    for [fish, with] in [[60i16, 61], [3, 0]] {
                        cases.push(DrawnCase {
                            numbers: [goods, specialty, down, fish, with, 0],
                            ..window
                        });
                    }
                }
            }
        }
    }
    assert_drawn_as_the_original("PediaWin_CargoLine", &cases, |case, game, system| {
        let [goods, specialty, down, fish, with, _] = case.numbers;
        *game = game_with_named_goods(case);
        game.misc_words[MISC_FISH] = fish;
        game.misc_words[MISC_WITH] = with;
        pedia_win_cargo_line(
            game,
            system,
            &case.port(),
            &case.frame(),
            goods,
            specialty,
            down,
        );
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "PediaWin_CargoLine is asked for goods 20 of the 20 that have names")]
fn a_cargo_line_about_goods_without_a_name_is_refused() {
    let case = DrawnCase::PLAIN;
    let game = game_with_named_goods(&case);
    pedia_win_cargo_line(
        &game,
        &mut case.system(),
        &case.port(),
        &case.frame(),
        20,
        -1,
        0,
    );
}

/// Colonies that exist, the first, a middle and the last; one past those that exist, whose
/// amounts are drawn while the first colony is current; and no colonies at all. Amounts
/// that pass a hundred along the strip, that are all above it, below nought, far above the
/// warehouse, and exact hundreds; warehouses of each level; a custom house that is there
/// and not, selling none, all and some of the goods; shown at once and not.
///
/// Left out: colonies before the first, whose amounts lie outside the colony table, which
/// the port refuses.
#[test]
fn colony_win_draw_market_matches_the_original() {
    const HEADER_COLONY_COUNT_OFFSET: usize = 30;
    const COLONY_CUSTOM_HOUSE_BUILDINGS_OFFSET: usize = 134;
    const COLONY_CUSTOM_HOUSE_GOODS_OFFSET: usize = 138;
    const COLONY_WAREHOUSE_LEVEL_OFFSET: usize = 149;
    const COLONY_STOCK_OFFSET: usize = 154;
    const COLONIES: [[i16; 2]; 5] = [[0, 4], [1, 4], [3, 4], [5, 4], [0, 0]];
    const STOCKS: [[i16; 2]; 5] = [[0, 7], [95, 50], [-30, 3], [100, 100], [32000, 40]];
    const HOUSES: [[i16; 3]; 5] = [
        [0, 0, 0],
        [1, -1, 4],
        [2, 0xa5a5u16 as i16, 0xfb],
        [0, -1, 0xfb],
        [9, 0x5a5a, 0xff],
    ];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for [colony, colony_count] in COLONIES {
            for shown_at_once in [0, 3] {
                for [first_stock, stock_step] in STOCKS {
                    for [warehouse_level, custom_goods, buildings] in HOUSES {
                        let mut more = [0; 10];
                        more[..6].copy_from_slice(&[
                            colony_count,
                            first_stock,
                            stock_step,
                            warehouse_level,
                            custom_goods,
                            buildings,
                        ]);
                        cases.push(DrawnCase {
                            numbers: [colony, shown_at_once, 0, 0, 0, 0],
                            more,
                            ..window
                        });
                    }
                }
            }
        }
    }
    assert_drawn_as_the_original("ColonyWin_DrawMarket", &cases, |case, game, system| {
        let [colony, shown_at_once, ..] = case.numbers;
        let [colony_count, first_stock, stock_step, warehouse_level, custom_goods, buildings, ..] =
            case.more;
        game.header.0[HEADER_COLONY_COUNT_OFFSET..HEADER_COLONY_COUNT_OFFSET + 2]
            .copy_from_slice(&colony_count.to_le_bytes());
        let shown = colony as usize;
        let current = if colony < colony_count { shown } else { 0 };
        if current != shown {
            game.colonies[current].0[COLONY_CUSTOM_HOUSE_BUILDINGS_OFFSET] = !buildings as u8;
            game.colonies[shown].0[COLONY_WAREHOUSE_LEVEL_OFFSET] = (warehouse_level + 1) as u8;
            game.colonies[shown].0
                [COLONY_CUSTOM_HOUSE_GOODS_OFFSET..COLONY_CUSTOM_HOUSE_GOODS_OFFSET + 2]
                .copy_from_slice(&(!custom_goods).to_le_bytes());
        }
        for goods in 0..16 {
            let stock = first_stock + goods as i16 * stock_step;
            let place = COLONY_STOCK_OFFSET + 2 * goods;
            game.colonies[shown].0[place..place + 2].copy_from_slice(&stock.to_le_bytes());
        }
        game.colonies[shown].0[COLONY_CUSTOM_HOUSE_BUILDINGS_OFFSET] = buildings as u8;
        game.colonies[current].0[COLONY_WAREHOUSE_LEVEL_OFFSET] = warehouse_level as u8;
        game.colonies[current].0
            [COLONY_CUSTOM_HOUSE_GOODS_OFFSET..COLONY_CUSTOM_HOUSE_GOODS_OFFSET + 2]
            .copy_from_slice(&custom_goods.to_le_bytes());

        let port = case.port();
        let picture = picture_port_of(case);
        let frame = case.frame();
        let colony_screen = ScreenPicture {
            window_port: &port,
            picture: &picture,
            shown_at: &frame.rect,
        };
        let window = ColonyWindow { colony, panel: 0 };
        colony_win_draw_market(
            game,
            system,
            &colony_screen,
            &case.screen(),
            &window,
            shown_at_once != 0,
        );
        [
            game.current.colony_requested,
            game.current.colony_record as i16,
        ]
    });
}

/// The people of one colony who do one job, as a case of the row gives them.
struct PeopleAtWork {
    colony_count: i16,
    population: i16,
    jobs: [u8; PEOPLE_DRAWN],
    specialties: [u8; PEOPLE_DRAWN],
}

/// How many people's jobs and specialities a case of the row gives.
const PEOPLE_DRAWN: usize = 8;

impl PeopleAtWork {
    fn to_more(&self) -> [i16; 10] {
        let mut more = [0; 10];
        more[0] = self.colony_count;
        more[1] = self.population;
        for (pair, people) in self.jobs.chunks(2).enumerate() {
            more[2 + pair] = i16::from_le_bytes([people[0], people[1]]);
        }
        for (pair, people) in self.specialties.chunks(2).enumerate() {
            more[6 + pair] = i16::from_le_bytes([people[0], people[1]]);
        }
        more
    }

    fn from_more(more: &[i16; 10]) -> Self {
        let mut jobs = [0; PEOPLE_DRAWN];
        let mut specialties = [0; PEOPLE_DRAWN];
        for pair in 0..PEOPLE_DRAWN / 2 {
            jobs[2 * pair..2 * pair + 2].copy_from_slice(&more[2 + pair].to_le_bytes());
            specialties[2 * pair..2 * pair + 2].copy_from_slice(&more[6 + pair].to_le_bytes());
        }
        PeopleAtWork {
            colony_count: more[0],
            population: more[1],
            jobs,
            specialties,
        }
    }

    fn put_into(&self, game: &mut Game, colony: i16) {
        const HEADER_COLONY_COUNT_OFFSET: usize = 30;
        game.header.0[HEADER_COLONY_COUNT_OFFSET..HEADER_COLONY_COUNT_OFFSET + 2]
            .copy_from_slice(&self.colony_count.to_le_bytes());
        let record = &mut game.colonies[colony as usize];
        record.set_population(self.population as i8);
        record.0[JOBS_OFFSET..JOBS_OFFSET + PEOPLE_DRAWN].copy_from_slice(&self.jobs);
        record.0[SPECIALTIES_OFFSET..SPECIALTIES_OFFSET + PEOPLE_DRAWN]
            .copy_from_slice(&self.specialties);
    }
}

/// The colony screen's program spans of the five kinds of slot.
const PROGRAM_SLOT_SPANS: [i16; SLOT_KINDS] = [0x20, 0x2a, 0x32, 0x82, 0];
/// The colour the oracle's runner gives the chosen colonist's box.
const SELECTION_TEXT_COLOUR: u8 = 0x4b;

/// Colonies within the count and past it (then the first colony's people are asked for
/// their jobs, the named one's for how many there are); jobs plain, of colonists, of the
/// equipped trained and untrained; none, one and many people doing the job; populations
/// negative, nought, within the people given and past them; each slot with room; the
/// chosen colonist none, among the people, doing the job and not.
///
/// Left out: the last slot, whose span of nought fits no picture, so that the original
/// lays its row out for ever (B65) and the port refuses it; soldiers and dragoons, whose pictures depend on the units of the colony's
/// square; jobs whose pictures lie past the icon table; populations past the colony's
/// jobs, which the port refuses.
#[test]
fn colony_win_draw_individual_matches_the_original() {
    const COLONIES: [[i16; 2]; 4] = [[0, 1], [2, 4], [1, 4], [3, 2]];
    const JOBS: [i16; 5] = [0, 5, 19, 22, 27];
    const POPULATIONS: [i16; 4] = [-1, 0, 5, 12];
    const CHOSEN: [i16; 4] = [-1, 0, 3, 9];
    const JOB_PATTERNS: [[u8; PEOPLE_DRAWN]; 3] = [
        [0, 5, 5, 19, 0, 22, 27, 5],
        [5; PEOPLE_DRAWN],
        [27, 22, 19, 27, 0, 5, 22, 0],
    ];
    const SPECIALTY_PATTERNS: [[u8; PEOPLE_DRAWN]; 3] = [
        [0, 1, 2, 3, 4, 5, 6, 7],
        [19, 28, 19, 22, 5, 0, 27, 28],
        [28; PEOPLE_DRAWN],
    ];
    const PLACES: [[i16; 2]; 3] = [[0, 0], [7, -3], [-20, 40]];
    const SLOTS_WITH_ROOM: usize = SLOT_KINDS - 1;

    let mut cases = Vec::new();
    let mut variety = 0usize;
    for window in drawn_windows() {
        for [colony, colony_count] in COLONIES {
            for job in JOBS {
                for population in POPULATIONS {
                    for chosen in CHOSEN {
                        for jobs in JOB_PATTERNS {
                            variety += 1;
                            let people = PeopleAtWork {
                                colony_count,
                                population,
                                jobs,
                                specialties: SPECIALTY_PATTERNS[variety % 3],
                            };
                            let [x, y] = PLACES[variety % PLACES.len()];
                            let slot = (variety % SLOTS_WITH_ROOM) as i16;
                            cases.push(DrawnCase {
                                numbers: [colony, job, x, y, slot, chosen],
                                more: people.to_more(),
                                ..window
                            });
                        }
                    }
                }
            }
        }
    }
    assert_drawn_as_the_original("ColonyWin_DrawIndividual", &cases, |case, game, system| {
        let [colony, job, x, y, slot, chosen] = case.numbers;
        PeopleAtWork::from_more(&case.more).put_into(game, colony);
        game.slot_spans = PROGRAM_SLOT_SPANS;
        game.selected_colonist = chosen;
        game.text_color = SELECTION_TEXT_COLOUR;
        let window = ColonyWindow { colony, panel: 0 };
        colony_win_draw_individual(
            game,
            system,
            &case.port(),
            &case.frame().rect,
            &window,
            job,
            x,
            y,
            slot,
        );
        [0, 0]
    });
}

#[test]
#[should_panic(expected = "ColonyWin_DrawIndividual reads the span of slot 5 of 5")]
fn a_slot_past_the_kinds_is_refused() {
    let case = DrawnCase {
        numbers: [0, 0, 0, 0, SLOT_KINDS as i16, -1],
        ..DrawnCase::PLAIN
    };
    colony_win_draw_individual(
        &mut case.game(),
        &mut case.system(),
        &case.port(),
        &case.frame().rect,
        &ColonyWindow {
            colony: 0,
            panel: 0,
        },
        0,
        0,
        0,
        case.numbers[4],
    );
}

/// Matches the runner of ColonyWin_DoBuildingFizzle in `oracle/groups/window_system.c`.
const DRAWN_PIXELS: FarPointer = FarPointer(0x1060_3900);
const DRAWN_ROWS: FarPointer = FarPointer(0x1060_3a00);
const LABELS_BEFORE: i16 = 0x77;

fn building_picture_width(resource: i16) -> i16 {
    10 + resource % 9
}

fn building_picture_height(resource: i16) -> i16 {
    6 + resource % 4
}

fn building_of_layout(layout: i16, place: usize) -> i8 {
    const WAREHOUSE: i8 = 15;
    const STABLES: i8 = 17;
    match layout {
        1 => (SITE_COUNT - 1 - place) as i8,
        2 if place % 2 == 1 => STABLES,
        2 => WAREHOUSE,
        _ => place as i8,
    }
}

/// The building bits of the stockade, the warehouse and the stables, as the runner sets
/// them from the case's choice of them: the byte and the bit.
const OWNED_BUILDING_BITS: [(usize, u8); 3] = [(0, 0x01), (1, 0x80), (2, 0x02)];

/// No new building, and the stockade, the warehouse, the stables, two others and one at no
/// place; every choice of the stockade, the warehouse and the stables; places holding the
/// buildings in order, in reverse, and only the warehouse and the stables; the icons'
/// counts shown and not; colonies within the count and past it; and the generator starting
/// from several states.
#[test]
fn colony_win_do_building_fizzle_matches_the_original() {
    const NEW_BUILDINGS: [i16; 7] = [-1, 0, 15, 17, 5, 14, 30];
    const COLONIES: [[i16; 2]; 3] = [[0, 1], [2, 4], [3, 2]];
    const RANDOM_STATES: [u32; 3] = [0, 0x56da_ebe3, 0x1234_5678];
    const HEADER_COLONY_COUNT_OFFSET: usize = 30;

    let windows = drawn_windows();
    let mut cases = Vec::new();
    let mut case_number = 0usize;
    for layout in 0..3 {
        for new_building in NEW_BUILDINGS {
            for owned in 0..8 {
                case_number += 1;
                let [colony, colony_count] = COLONIES[case_number % COLONIES.len()];
                let random = RANDOM_STATES[case_number % RANDOM_STATES.len()];
                let mut more = [0; 10];
                more[0] = random as i16;
                more[1] = (random >> 16) as i16;
                let icon_counts = (case_number % 2) as i16;
                cases.push(DrawnCase {
                    numbers: [
                        colony,
                        new_building,
                        owned,
                        icon_counts,
                        colony_count,
                        layout,
                    ],
                    more,
                    ..windows[case_number % windows.len()]
                });
            }
        }
    }
    assert_drawn_with_more_as_the_original(
        "ColonyWin_DoBuildingFizzle",
        &cases,
        |case, game, system| {
            let [colony, new_building, owned, icon_counts, colony_count, layout] = case.numbers;
            game.header.0[HEADER_COLONY_COUNT_OFFSET..][..2]
                .copy_from_slice(&colony_count.to_le_bytes());
            let building_bits = &mut game.colonies[colony as usize].0[BUILDING_BITS_OFFSET..][..6];
            building_bits.fill(0);
            for (choice, (byte, bit)) in OWNED_BUILDING_BITS.into_iter().enumerate() {
                if owned & (1 << choice) != 0 {
                    building_bits[byte] |= bit;
                }
            }
            game.new_building = new_building;
            game.show_icon_counts = icon_counts as u8;
            game.draw_labels = LABELS_BEFORE;
            game.site_buildings = std::array::from_fn(|place| building_of_layout(layout, place));
            game.site_places = std::array::from_fn(|place| Point {
                x: 8 * place as i16,
                y: 3 * place as i16 + 1,
            });
            game.random.state =
                u32::from(case.more[0] as u16) | u32::from(case.more[1] as u16) << 16;
            system.picture_widths = Some(building_picture_width);
            system.picture_heights = Some(building_picture_height);
            system.made_ports_get_rows = true;
            let window = ChildWindowParts {
                window: GameWindowParts {
                    port: Port {
                        pixels: DRAWN_PIXELS,
                        rows: DRAWN_ROWS,
                        ..case.port()
                    },
                    screen: case.screen(),
                    table: EventTable::EMPTY,
                    events: EventWindow::default(),
                    dialog: DialogWindow::default(),
                    game: GameWindow::default(),
                },
                frame: case.frame(),
                message: OwnMessage::BLANK,
                minimize_button: ImageButton::default(),
            };
            colony_win_do_building_fizzle(
                game,
                system,
                &window,
                &ColonyWindow { colony, panel: 0 },
            );
            (
                [game.new_building, game.draw_labels],
                game.random.state.to_le_bytes().to_vec(),
            )
        },
    );
}

/// Colonies within the count and past it; every kind of site, those with ground and the one
/// without; places at the window's origin and away from it either way.
#[test]
fn colony_win_draw_atree_matches_the_original() {
    const COLONIES: [[i16; 2]; 3] = [[0, 1], [2, 4], [3, 2]];
    const SITE_KINDS: i16 = 5;
    const PLACES: [[i16; 2]; 3] = [[0, 0], [0x6c, 0x2a], [-20, 40]];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for [colony, colony_count] in COLONIES {
            for kind in 0..SITE_KINDS {
                for [x, y] in PLACES {
                    cases.push(DrawnCase {
                        numbers: [colony, x, y, kind, colony_count, 0],
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("ColonyWin_DrawATree", &cases, |case, game, system| {
        let [colony, x, y, kind, colony_count, _] = case.numbers;
        game.header.0[HEADER_COLONY_COUNT_OFFSET..HEADER_COLONY_COUNT_OFFSET + 2]
            .copy_from_slice(&colony_count.to_le_bytes());
        let window = ColonyWindow { colony, panel: 0 };
        colony_win_draw_atree(
            game,
            system,
            &case.port(),
            &case.frame().rect,
            &window,
            x,
            y,
            kind,
        );
        [
            game.current.colony_requested,
            game.current.colony_record as i16,
        ]
    });
}

#[test]
#[should_panic(expected = "ColonyWin_DrawATree reads the ground of site kind 5 of 5")]
fn a_site_kind_past_the_table_is_refused() {
    let case = DrawnCase::PLAIN;
    colony_win_draw_atree(
        &mut case.game(),
        &mut case.system(),
        &case.port(),
        &case.frame().rect,
        &ColonyWindow {
            colony: 0,
            panel: 0,
        },
        0,
        0,
        5,
    );
}

/// A unit's cargo as a case of the info window's row gives it.
struct CarriedGoods {
    slot_count: u8,
    goods_bytes: [u8; 3],
    amounts: [u8; 6],
}

impl CarriedGoods {
    fn roll(dice: &mut Dice, slot_count: u8) -> Self {
        let goods_bytes = std::array::from_fn(|_| dice.roll(0x100) as u8);
        let amounts = std::array::from_fn(|_| dice.pick(&[0, 1, 50, 99, 100, 255]));
        CarriedGoods {
            slot_count,
            goods_bytes,
            amounts,
        }
    }

    fn goods(&self, slot: usize) -> u8 {
        self.goods_bytes[slot / 2] >> (4 * (slot % 2)) & 0x0f
    }

    fn to_more(&self) -> [i16; 10] {
        let pair = |low: u8, high: u8| i16::from_le_bytes([low, high]);
        let [first, second, third] = self.goods_bytes;
        let mut more = [0; 10];
        more[0] = i16::from(self.slot_count);
        more[1] = pair(first, second);
        more[2] = pair(third, 0);
        for (number, amounts) in self.amounts.chunks(2).enumerate() {
            more[3 + number] = pair(amounts[0], amounts[1]);
        }
        more
    }

    fn from_more(more: &[i16; 10]) -> Self {
        let [first, second] = more[1].to_le_bytes();
        let [third, _] = more[2].to_le_bytes();
        let mut amounts = [0; 6];
        for number in 0..3 {
            amounts[2 * number..2 * number + 2].copy_from_slice(&more[3 + number].to_le_bytes());
        }
        CarriedGoods {
            slot_count: more[0] as u8,
            goods_bytes: [first, second, third],
            amounts,
        }
    }

    /// Whether every load's value times its amount fits 16 bits, where the oracle's 32-bit
    /// int and the game's 16-bit one agree.
    fn sorts_within_16_bits(&self, owner: u8, value_step: i16) -> bool {
        (0..usize::from(self.slot_count)).all(|slot| {
            let goods = self.goods(slot);
            let value = match goods {
                14 | 15 => 0,
                8 => 1,
                _ => i32::from(cargo_goods_value(owner & 0x0f, goods, value_step)) << 4,
            };
            i16::try_from(value * i32::from(self.amounts[slot])).is_ok()
        })
    }

    fn put_into(&self, game: &mut Game, unit: usize) {
        use colonization_rules::unit::{CARGO_COUNT_OFFSET, CARGO_OFFSET, HOLD_OFFSET};
        let record = &mut game.units.records[unit].0;
        record[CARGO_COUNT_OFFSET] = self.slot_count;
        record[CARGO_OFFSET..CARGO_OFFSET + 3].copy_from_slice(&self.goods_bytes);
        record[HOLD_OFFSET..HOLD_OFFSET + 6].copy_from_slice(&self.amounts);
    }
}

/// What the oracle's runner makes each nation value each kind of goods at.
fn cargo_goods_value(nation: u8, goods: u8, value_step: i16) -> u8 {
    (i16::from(goods) * value_step + i16::from(nation)) as u8
}

/// Units using none to all six cargo slots, of random goods and amounts of nought, under
/// and over a full load; owned by each European nation, with flags beside the owner;
/// rows that fit the port at once, that shrink, that start past it, and ports too narrow to
/// leave room for any row; pictures of loads
/// as numbered, wider, and narrower to below nought; values that sort in each order.
///
/// Left out: loads whose value times their amount leaves 16 bits, where the oracle's
/// 32-bit int sorts them differently from the original; owners past the European nations,
/// whose values the port refuses to read.
#[test]
fn info_cargo_matches_the_original() {
    const PLACES: [i16; 5] = [0, 150, 400, 560, -40];
    const CASES_EACH: usize = 40;

    let narrow_port = DrawnCase {
        port_width: 10,
        ..DrawnCase::PLAIN
    };
    let mut dice = Dice(0x5eed);
    let mut cases = Vec::new();
    for window in drawn_windows().into_iter().chain([narrow_port]) {
        for slot_count in 0..=6 {
            for x in PLACES {
                for _ in 0..CASES_EACH {
                    let cargo = CarriedGoods::roll(&mut dice, slot_count);
                    let owner = dice.pick(&[0, 1, 2, 3, 0x83, 0x40]);
                    let unit = dice.pick(&[0, 3]);
                    let extra_width = dice.pick(&[0, 25, -8, 60]);
                    let value_step = dice.pick(&[1, 3, 17]);
                    if !cargo.sorts_within_16_bits(owner, value_step) {
                        continue;
                    }
                    cases.push(DrawnCase {
                        numbers: [unit, x, 7, i16::from(owner), extra_width, value_step],
                        more: cargo.to_more(),
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("InfoCargo", &cases, |case, game, system| {
        const FIRST_LOAD_PICTURE: usize = 0x17;
        const LOAD_PICTURES: usize = 0x20;
        let [unit, x, y, owner, extra_width, value_step] = case.numbers;
        let cargo = CarriedGoods::from_more(&case.more);
        cargo.put_into(game, unit as usize);
        game.units.records[unit as usize].0[colonization_rules::unit::OWNER_AND_FLAGS_OFFSET] =
            owner as u8;
        for (nation, values) in game.goods_values.iter_mut().enumerate() {
            for (goods, value) in values.iter_mut().enumerate() {
                *value = cargo_goods_value(nation as u8, goods as u8, value_step);
            }
        }
        for picture in &mut game.icon_sprites[FIRST_LOAD_PICTURE..][..LOAD_PICTURES] {
            picture.area.right += extra_width;
        }
        info_cargo(game, system, &case.port(), unit, x, y);
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "InfoCargo sorts 7 cargo slots, past the 6 its lists hold")]
fn a_unit_using_seven_cargo_slots_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    game.units.records[0].0[colonization_rules::unit::CARGO_COUNT_OFFSET] = 7;
    info_cargo(&game, &mut case.system(), &case.port(), 0, 0, 0);
}

#[test]
#[should_panic(expected = "InfoCargo reads the goods values of nation 4, past the European ones")]
fn cargo_of_a_nation_past_the_european_ones_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    let cargo = CarriedGoods {
        slot_count: 1,
        goods_bytes: [1, 0, 0],
        amounts: [10, 0, 0, 0, 0, 0],
    };
    cargo.put_into(&mut game, 0);
    game.units.records[0].0[colonization_rules::unit::OWNER_AND_FLAGS_OFFSET] = 4;
    info_cargo(&game, &mut case.system(), &case.port(), 0, 0, 0);
}

/// How many specialities the oracle's runner cycles the colony's people through.
const SPECIALITY_KINDS: i16 = 29;

fn high_byte(number: i16) -> i16 {
    i16::from((number >> 8) as i8)
}

fn low_byte(number: i16) -> i16 {
    i16::from(number as i8)
}

fn byte_pair(low: i16, high: i16) -> i16 {
    i16::from_le_bytes([low as u8, high as u8])
}

/// The colony, its people and its tallies as a case of the colony screen's panel of
/// people gives them, as `oracle/groups/window_system.c` says.
fn put_colonists_case_into(game: &mut Game, case: &DrawnCase) {
    use colonization_rules::colony::{BELLS_OFFSET, NATION_OFFSET};
    use colonization_rules::nation::NationControl;
    use colonization_rules::unit::{UnitKind, SPECIALTY_OFFSET};
    const HEADER_COLONY_COUNT_OFFSET: usize = 30;
    const HEADER_DIFFICULTY_OFFSET: usize = 38;
    const BELLS_FOR_ALL: i32 = 100;
    const SQUARE_UNIT_KIND: u8 = 1;
    const FOOD: usize = 0;
    const CROSSES: usize = 17;
    const BELLS_MADE: usize = 18;

    let colony = case.numbers[0] as usize;
    let more = case.more;
    let colony_count = more[0] & 0xff;
    game.header.0[HEADER_COLONY_COUNT_OFFSET..HEADER_COLONY_COUNT_OFFSET + 2]
        .copy_from_slice(&colony_count.to_le_bytes());
    game.header.0[HEADER_DIFFICULTY_OFFSET] = high_byte(more[0]) as u8;

    let inside = low_byte(more[1]);
    let on_square = high_byte(more[1]);
    let speciality_of = |person: i16| (more[2] & 0xff) + person * high_byte(more[2]);
    let record = &mut game.colonies[colony];
    record.set_population(inside as i8);
    for person in 0..inside {
        let job = if person % 3 == 2 { more[3] as u8 } else { 0 };
        record.0[JOBS_OFFSET + person as usize] = job;
        record.0[SPECIALTIES_OFFSET + person as usize] =
            (speciality_of(person) % SPECIALITY_KINDS) as u8;
    }
    record.0[NATION_OFFSET] = high_byte(more[3]) as u8;
    record.0[BELLS_OFFSET..BELLS_OFFSET + 4].copy_from_slice(&i32::from(more[5]).to_le_bytes());
    record.set_bells_for_full_support(BELLS_FOR_ALL);

    game.colony_square_colonists = on_square;
    game.colony_square_first_unit = if on_square > 0 { 0 } else { -1 };
    game.unit_type_jobs[usize::from(SQUARE_UNIT_KIND)].0[0] = 0;
    for unit in 0..on_square {
        let record = &mut game.units.records[unit as usize];
        record.set_kind(UnitKind(SQUARE_UNIT_KIND));
        record.0[SPECIALTY_OFFSET] = (speciality_of(inside + unit) % SPECIALITY_KINDS) as u8;
        record.set_unit_below(if unit + 1 < on_square { unit + 1 } else { -1 });
    }
    for nation_text in game.nation_texts.iter_mut() {
        nation_text.set_control(NationControl(low_byte(more[4]) as i8));
    }
    game.fish_food = high_byte(more[4]) as u8;
    game.cash_flow.production[FOOD] = more[6];
    game.cash_flow.consumption[FOOD] = more[7];
    game.cash_flow.deficit[FOOD] = more[8];
    game.cash_flow.production[CROSSES] = more[9] & 0xff;
    game.cash_flow.production[BELLS_MADE] = i16::from(high_byte(more[9]) as u8);

    game.scout_visit = high_byte(case.numbers[1]);
    game.selected_colonist = case.numbers[2];
    game.row_colonist = low_byte(case.numbers[3]);
    game.text_color = high_byte(case.numbers[3]) as u8;
    game.show_icon_counts = high_byte(case.numbers[5]) as u8;
    game.panel_mode = low_byte(case.numbers[4]);
    game.panel_toggle = high_byte(case.numbers[4]);
    game.portrait_gap = 0;
}

/// Random colonies of none, one and many people inside, some with colonists on their
/// square, of each speciality and of jobs that show a colonist and those that show a
/// tool; rows that fit at once, rows squeezed until portraits overlap, and crowds of fifty
/// and more, whose people past the colony's list of jobs have the bytes that follow it; each colonist
/// picked on the screen and in the panel's row, in each panel mode, with a scout visiting
/// and not; food eaten and left over with fish and without, food short, crosses and
/// bells, counted and not; shares of rebels from none to all, at each difficulty, for
/// owners played by a person, by the computer, and past the European nations; the panel
/// copied and not.
///
/// Left out: soldiers and dragoons, whose pictures depend on the units on the square;
/// colonies past the count, whose people the original looks for in the first colony.
#[test]
fn colony_win_draw_colonists_matches_the_original() {
    const CASES_EACH: usize = 600;

    let mut dice = Dice(0xc010);
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for _ in 0..CASES_EACH {
            let colony = dice.pick(&[0, 1, 3]);
            let colony_count = colony + dice.pick(&[1, 2]);
            let difficulty = dice.roll(5) as i16;
            let is_crowded = dice.one_in(6);
            let (inside, on_square, first_speciality, speciality_step) = if is_crowded {
                (
                    dice.pick(&[49, 50]),
                    dice.pick(&[0, 12]),
                    dice.pick(&[0, 5, 8]),
                    dice.pick(&[0, 1, 7]),
                )
            } else {
                (
                    dice.pick(&[0, 1, 3, 8, 16, 24, -1]),
                    dice.pick(&[0, 0, 1, 3]),
                    dice.roll(29) as i16,
                    dice.pick(&[0, 1, 5, 7]),
                )
            };
            let (food_made, food_eaten) = if is_crowded {
                (dice.pick(&[0, 8]), dice.pick(&[0, 6]))
            } else {
                (dice.pick(&[0, 8, 14, 30]), dice.pick(&[0, 6, 10, 20]))
            };
            let job = dice.pick(&[0, 5, 20, 22, 25]);
            let owner = dice.pick(&[0, 1, 3, 4, 7]);
            let control = dice.pick(&[0, 0, 1, 2]);
            let fish = dice.pick(&[0, 4, 12]);
            let bells = dice.pick(&[0, 30, 50, 99, 100, 150, -20]);
            let more = [
                byte_pair(colony_count, difficulty),
                byte_pair(inside, on_square),
                byte_pair(first_speciality, speciality_step),
                byte_pair(job, owner),
                byte_pair(control, fish),
                bells,
                food_made,
                food_eaten,
                dice.pick(&[0, 0, 5, -3]),
                byte_pair(dice.pick(&[0, 3]), dice.pick(&[0, 4])),
            ];
            let numbers = [
                colony,
                byte_pair(dice.pick(&[0, 1]), dice.pick(&[0, 0, 1, 2])),
                dice.pick(&[-1, 0, 2, 5]),
                byte_pair(dice.pick(&[-1, 1, 4]), dice.pick(&[0, 0x4b])),
                byte_pair(dice.pick(&[0, 1, 2]), dice.pick(&[0, 1])),
                byte_pair(dice.pick(&[0, 1]), dice.pick(&[0, 1])),
            ];
            cases.push(DrawnCase {
                numbers,
                more,
                ..window
            });
        }
    }
    assert_drawn_as_the_original("ColonyWin_DrawColonists", &cases, |case, game, system| {
        put_colonists_case_into(game, case);
        let port = case.port();
        let picture = picture_port_of(case);
        let frame = case.frame();
        let colony_screen = ScreenPicture {
            window_port: &port,
            picture: &picture,
            shown_at: &frame.rect,
        };
        let window = ColonyWindow {
            colony: case.numbers[0],
            panel: low_byte(case.numbers[5]),
        };
        let redraw = low_byte(case.numbers[1]) != 0;
        colony_win_draw_colonists(
            game,
            system,
            &colony_screen,
            &case.screen(),
            &window,
            redraw,
        );
        [
            byte_pair(i16::from(game.portrait_gap), game.draw_labels),
            game.current.colony_record as i16,
        ]
    });
}

#[test]
#[should_panic(
    expected = "ColonyWin_DrawColonists never ends: no gap fits a row of 1 portraits 300 wide"
)]
fn a_portrait_wider_than_the_row_is_refused() {
    const PLAIN_COLONIST_PICTURE: usize = 0x52;
    let case = DrawnCase {
        more: [1, 1, 0, 0, 0, 0, 0, 0, 0, 0],
        ..DrawnCase::PLAIN
    };
    let mut game = case.game();
    put_colonists_case_into(&mut game, &case);
    game.icon_sprites[PLAIN_COLONIST_PICTURE].area.right = 300;
    let port = case.port();
    let picture = picture_port_of(&case);
    let frame = case.frame();
    let colony_screen = ScreenPicture {
        window_port: &port,
        picture: &picture,
        shown_at: &frame.rect,
    };
    let window = ColonyWindow {
        colony: 0,
        panel: 0,
    };
    colony_win_draw_colonists(
        &mut game,
        &mut case.system(),
        &colony_screen,
        &case.screen(),
        &window,
        false,
    );
}

/// What a case of the construction panel gives the item the colony builds.
struct ItemRecord {
    hammers: i16,
    tools_in_tens: i16,
    name: i16,
}

impl ItemRecord {
    fn put_into(&self, game: &mut Game, item: i16) {
        use colonization_rules::{building, unit_type};
        const BUILDING_KINDS: i16 = 42;
        const BUILDABLE_UNIT_KINDS: i16 = 7;
        const FIRST_BUILDABLE_UNIT_KIND: i16 = 11;
        const MISC_NOTHING_WORD: usize = 32;

        if (0..BUILDING_KINDS).contains(&item) {
            let record = &mut game.buildings[item as usize].0;
            record[building::NAME_OFFSET..building::NAME_OFFSET + 2]
                .copy_from_slice(&self.name.to_le_bytes());
            record[building::TOOLS_OFFSET] = self.tools_in_tens as u8;
            record[building::HAMMERS_OFFSET..building::HAMMERS_OFFSET + 2]
                .copy_from_slice(&self.hammers.to_le_bytes());
        } else if (BUILDING_KINDS..BUILDING_KINDS + BUILDABLE_UNIT_KINDS).contains(&item) {
            let unit_kind = item - BUILDING_KINDS + FIRST_BUILDABLE_UNIT_KIND;
            let record = &mut game.unit_types[unit_kind as usize].0;
            record[unit_type::NAME_OFFSET..unit_type::NAME_OFFSET + 2]
                .copy_from_slice(&self.name.to_le_bytes());
            record[unit_type::TOOLS_OFFSET] = self.tools_in_tens as u8;
            record[unit_type::HAMMERS_OFFSET] = self.hammers as u8;
        } else {
            game.misc_words[MISC_NOTHING_WORD] = self.name;
        }
    }
}

/// Colonies within the count and past it; no item, buildings, units and numbers past
/// both, and items of the record's byte read as negative; costs of nought, one, within a
/// row, past four rows and negative; tools needed and not, held and not; hammers put in
/// none, some, more than the cost and fewer than none; hammer pictures narrow and wide,
/// short and of negative height.
///
/// Left out: costs over 149 and hammer pictures under four wide, whose rows draw more
/// pictures than the oracle notes; hammer pictures wider than a row's span, where the original lays the row out for
/// ever (B65), and those it divides by nought (one less than nought, and past 0xb8),
/// which the port refuses; a cost of -32768, whose one less leaves 16 bits.
#[test]
fn colony_win_draw_production_matches_the_original() {
    const COLONIES: [[i16; 2]; 3] = [[0, 1], [2, 4], [3, 2]];
    const ITEMS: [i16; 9] = [-1, 0, 5, 41, 42, 48, 49, 120, 200];
    const COSTS: [[i16; 2]; 7] = [
        [0, 0],
        [1, 2],
        [52, 0],
        [140, -3],
        [149, 5],
        [-5, 25],
        [100, 1],
    ];
    const HAMMERS_PUT_IN: [i16; 4] = [0, 30, 400, -10];
    const TOOLS_HELD: [i16; 3] = [0, 20, -1];
    const HAMMER_SIZES: [[i16; 2]; 6] = [[12, 10], [4, 9], [30, 1], [100, -4], [174, 7], [-2, 8]];
    const HIGHLIGHT_COLOR: i16 = 0x4b;
    const REQUIRES_TEXT: i16 = 7;
    const TOOLS_TEXT: i16 = 9;

    let mut cases = Vec::new();
    let mut variety = 0usize;
    for window in drawn_windows() {
        for [colony, colony_count] in COLONIES {
            for item in ITEMS {
                for [hammers, tools_in_tens] in COSTS {
                    for hammers_put_in in HAMMERS_PUT_IN {
                        variety += 1;
                        let [width, height] = HAMMER_SIZES[variety % HAMMER_SIZES.len()];
                        let tools_held = TOOLS_HELD[variety % TOOLS_HELD.len()];
                        let name = (variety % 60) as i16;
                        let mut more = [0; 10];
                        more[..7].copy_from_slice(&[
                            colony_count,
                            hammers,
                            tools_in_tens,
                            name,
                            HIGHLIGHT_COLOR,
                            REQUIRES_TEXT,
                            TOOLS_TEXT,
                        ]);
                        cases.push(DrawnCase {
                            numbers: [colony, item, hammers_put_in, tools_held, width, height],
                            more,
                            ..window
                        });
                    }
                }
            }
        }
    }
    assert_drawn_as_the_original("ColonyWin_DrawProduction", &cases, |case, game, system| {
        use colonization_rules::colony::{CONSTRUCTION_ITEM_OFFSET, HAMMERS_OFFSET, STOCK_OFFSET};
        const HAMMERS_PICTURE: usize = 0x37;
        const MISC_REQUIRES_WORD: usize = 43;
        const TOOLS_GOODS: usize = 14;

        let [colony, item, hammers_put_in, tools_held, width, height] = case.numbers;
        let [colony_count, hammers, tools_in_tens, name, highlight, requires, tools, ..] =
            case.more;
        game.header.0[30..32].copy_from_slice(&colony_count.to_le_bytes());
        let record = &mut game.colonies[colony as usize].0;
        record[CONSTRUCTION_ITEM_OFFSET] = item as u8;
        record[HAMMERS_OFFSET..HAMMERS_OFFSET + 2].copy_from_slice(&hammers_put_in.to_le_bytes());
        let tools_stock = STOCK_OFFSET + 2 * TOOLS_GOODS;
        record[tools_stock..tools_stock + 2].copy_from_slice(&tools_held.to_le_bytes());
        game.icon_sprites[HAMMERS_PICTURE].area.right = width;
        game.icon_sprites[HAMMERS_PICTURE].area.bottom = height;
        let record = ItemRecord {
            hammers,
            tools_in_tens,
            name,
        };
        record.put_into(game, i16::from(item as u8 as i8));
        game.text_color = highlight as u8;
        game.misc_words[MISC_REQUIRES_WORD] = requires;
        game.goods_name_words[TOOLS_GOODS] = tools;
        colony_win_draw_production(
            game,
            system,
            &case.port(),
            &case.frame().rect,
            &ColonyWindow { colony, panel: 0 },
        );
        [
            game.current.colony_requested,
            game.current.colony_record as i16,
        ]
    });
}

#[test]
#[should_panic(expected = "ColonyWin_DrawProduction divides 185 by 0 for a hammer -1 wide")]
fn a_hammer_one_less_than_nought_wide_is_refused() {
    const HAMMERS_PICTURE: usize = 0x37;
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    game.icon_sprites[HAMMERS_PICTURE].area.right = -1;
    colony_win_draw_production(
        &mut game,
        &mut case.system(),
        &case.port(),
        &case.frame().rect,
        &ColonyWindow {
            colony: 0,
            panel: 0,
        },
    );
}

/// What a colony makes in a turn, as a case of the make list gives it.
struct MadeInATurn {
    made_goods: u16,
    lumber_cut: i16,
    short_goods: u16,
    /// How much of the first kind of goods and how much more of each next kind: made,
    /// out of the stock, and short.
    made: [i16; 2],
    from_stock: [i16; 2],
    short: [i16; 2],
    /// The kind the first kind of goods is made from, and how much higher each next is.
    inputs: [i16; 2],
    lumber_used: i16,
    hammers: i16,
}

const NOTHING_MADE: MadeInATurn = MadeInATurn {
    made_goods: 0,
    lumber_cut: 0,
    short_goods: 0,
    made: [0, 0],
    from_stock: [0, 0],
    short: [0, 0],
    inputs: [-1, 0],
    lumber_used: 0,
    hammers: 0,
};
/// Each made kind of goods is made from the kind eight before it.
const MADE_FROM_RAW: [i16; 2] = [-8, 1];
const GOODS_OFF_THE_LAND: u16 = 0x00ff;
const GOODS_OF_BUILDINGS: u16 = 0xff00;
const LUMBER_BIT: u16 = 1 << 5;

/// Colonies that exist, one past them and one before the first, for which the first
/// colony becomes current; counts written over stacks, not written, and asked for by a
/// number above 127. Of the goods off the land: none, all with nothing from the stock,
/// with the same amount from the stock, some with growing amounts, and every other kind. Of the
/// goods of buildings: none, all with nothing short, made from nothing, made from kinds
/// that are short by less, as much and more than is made, short while nothing is made,
/// and made from the first kind of goods and from the kind before it, which is none. Of
/// lumber: none, more cut than used with some and none used, as much, less, none cut with
/// some from the stock, and a count below nought, which compares as a large one. Of
/// hammers: none, some with none unmade, as many unmade as made, fewer, and more.
///
/// Left out: goods made from a kind past those tallied, which the port refuses; amounts
/// whose sums pass 16 bits; and rows of more calls than a case compares.
#[test]
fn colony_win_draw_make_list_matches_the_original() {
    const HEADER_COLONY_COUNT_OFFSET: usize = 30;
    const COLONIES: [[i16; 2]; 4] = [[0, 4], [3, 4], [4, 4], [-1, 4]];
    const SHOWN_COUNTS: [i16; 3] = [0, 1, 0x80];
    let turns = [
        NOTHING_MADE,
        MadeInATurn {
            made_goods: GOODS_OFF_THE_LAND,
            made: [1, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            made_goods: GOODS_OFF_THE_LAND,
            made: [2, 0],
            from_stock: [1, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            made_goods: 0x001e,
            made: [1, 0],
            from_stock: [0, 1],
            ..NOTHING_MADE
        },
        MadeInATurn {
            made_goods: 0x0055,
            made: [0, 1],
            from_stock: [3, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            made_goods: GOODS_OF_BUILDINGS,
            made: [1, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            made_goods: GOODS_OF_BUILDINGS,
            made: [2, 0],
            short_goods: 0x00ff,
            short: [1, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            made_goods: GOODS_OF_BUILDINGS,
            made: [2, 0],
            short_goods: 0x00ff,
            short: [1, 0],
            inputs: MADE_FROM_RAW,
            ..NOTHING_MADE
        },
        MadeInATurn {
            made_goods: GOODS_OF_BUILDINGS,
            made: [2, 0],
            short_goods: 0x00aa,
            short: [0, 1],
            inputs: MADE_FROM_RAW,
            ..NOTHING_MADE
        },
        MadeInATurn {
            made_goods: 0x5500,
            made: [3, 0],
            short_goods: 0x000f,
            short: [3, 0],
            inputs: MADE_FROM_RAW,
            ..NOTHING_MADE
        },
        MadeInATurn {
            short_goods: 0x00c3,
            short: [2, 0],
            inputs: MADE_FROM_RAW,
            ..NOTHING_MADE
        },
        MadeInATurn {
            made_goods: 0x0300,
            made: [1, 0],
            short_goods: 0xffff,
            short: [2, 0],
            inputs: [-9, 1],
            ..NOTHING_MADE
        },
        MadeInATurn {
            short_goods: 0x000f,
            short: [1, 0],
            inputs: [11, -1],
            ..NOTHING_MADE
        },
        MadeInATurn {
            lumber_cut: 5,
            lumber_used: 2,
            ..NOTHING_MADE
        },
        MadeInATurn {
            lumber_cut: 3,
            from_stock: [4, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            lumber_cut: 3,
            lumber_used: 3,
            ..NOTHING_MADE
        },
        MadeInATurn {
            lumber_cut: 1,
            lumber_used: 4,
            from_stock: [2, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            lumber_used: 2,
            from_stock: [3, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            lumber_cut: -1,
            lumber_used: 3,
            from_stock: [2, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            lumber_cut: 2,
            lumber_used: -1,
            from_stock: [1, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            hammers: 4,
            ..NOTHING_MADE
        },
        MadeInATurn {
            hammers: 4,
            short_goods: LUMBER_BIT,
            short: [4, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            hammers: 6,
            short_goods: LUMBER_BIT,
            short: [2, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            hammers: 1,
            short_goods: LUMBER_BIT,
            short: [3, 0],
            ..NOTHING_MADE
        },
        MadeInATurn {
            made_goods: 0x0347,
            lumber_cut: 4,
            short_goods: 0x0024,
            made: [1, 0],
            from_stock: [1, 0],
            short: [1, 0],
            inputs: MADE_FROM_RAW,
            lumber_used: 1,
            hammers: 3,
        },
    ];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for [colony, colony_count] in COLONIES {
            for shown_counts in SHOWN_COUNTS {
                for turn in &turns {
                    let mut more = [0; 10];
                    more[0..2].copy_from_slice(&turn.made);
                    more[2..4].copy_from_slice(&turn.from_stock);
                    more[4..6].copy_from_slice(&turn.short);
                    more[6..8].copy_from_slice(&turn.inputs);
                    more[8] = turn.lumber_used;
                    more[9] = turn.hammers;
                    cases.push(DrawnCase {
                        numbers: [
                            colony,
                            shown_counts,
                            turn.made_goods as i16,
                            turn.lumber_cut,
                            turn.short_goods as i16,
                            colony_count,
                        ],
                        more,
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("ColonyWin_DrawMakeList", &cases, |case, game, system| {
        const LABELS_BEFORE_DRAWING: i16 = 7;
        let [colony, shown_counts, made_goods, lumber_cut, short_goods, colony_count] =
            case.numbers;
        let [made, made_step, from_stock, from_stock_step, short, short_step, input, input_step, lumber_used, hammers] =
            case.more;
        game.header.0[HEADER_COLONY_COUNT_OFFSET..HEADER_COLONY_COUNT_OFFSET + 2]
            .copy_from_slice(&colony_count.to_le_bytes());
        game.show_icon_counts = shown_counts as u8;
        game.draw_labels = LABELS_BEFORE_DRAWING;
        for goods in 0..20 {
            let step = goods as i16;
            let is_made = goods < 16 && made_goods >> goods & 1 != 0;
            let is_short = short_goods >> (goods & 15) & 1 != 0;
            game.cash_flow.production[goods] = if is_made { made + step * made_step } else { 0 };
            game.cash_flow.deficit[goods] = from_stock + step * from_stock_step;
            game.cash_flow.shortfall[goods] = if is_short {
                short + step * short_step
            } else {
                0
            };
            game.goods_input[goods] = (input + step * input_step) as i8;
            game.cash_flow.consumption[goods] = 0;
        }
        game.cash_flow.production[5] = lumber_cut;
        game.cash_flow.consumption[5] = lumber_used;
        game.cash_flow.production[16] = hammers;
        let window = ColonyWindow { colony, panel: 0 };
        colony_win_draw_make_list(game, system, &case.port(), &case.frame().rect, &window);
        [game.current.colony_requested, game.draw_labels]
    });
}

/// Each choice of boxes that the dialog shows, the first and the last of each family and
/// ones from the same family twice; the mouse choosing in each family, in none, and in one
/// the dialog does not have.
///
/// Left out: chosen boxes the dialog does not have, which the port refuses.
#[test]
fn customize_draw_it_matches_the_original() {
    const CHOSEN: [[i16; 4]; 4] = [[0, 3, 6, 9], [2, 5, 8, 11], [1, 4, 7, 10], [0, 1, 11, 11]];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for [first, second, third, fourth] in CHOSEN {
            for chosen_family in [0i16, 1, 2, 3, -1, 4] {
                cases.push(DrawnCase {
                    numbers: [first, second, third, fourth, chosen_family, 0],
                    ..window
                });
            }
        }
    }
    assert_drawn_as_the_original("Customize_DrawIt", &cases, |case, game, system| {
        let [first, second, third, fourth, chosen_family, _] = case.numbers;
        let inside = case.frame().rect;
        let boxes: [Rect; CUSTOMIZE_BOX_COUNT] = std::array::from_fn(|number| {
            let across = 3 * number as i16;
            let down = 5 * number as i16;
            Rect {
                left: inside.left + across,
                top: inside.top + down,
                right: inside.right + across,
                bottom: inside.bottom + down,
            }
        });
        let port = Port {
            bounds: Rect {
                left: 1,
                top: 2,
                right: case.port_width,
                bottom: 99,
            },
            ..case.port()
        };
        let choices = CustomizeChoices {
            boxes: &boxes,
            chosen_boxes: &[first, second, third, fourth],
            chosen_family,
        };
        customize_draw_it(
            game,
            system,
            &port,
            &picture_port_of(case),
            &case.screen(),
            &choices,
        );
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "Customize_DrawIt outlines box 12 of the 12")]
fn a_chosen_box_the_dialog_does_not_have_is_refused() {
    let case = DrawnCase::PLAIN;
    let boxes = [case.frame().rect; CUSTOMIZE_BOX_COUNT];
    let choices = CustomizeChoices {
        boxes: &boxes,
        chosen_boxes: &[0, 3, 6, 12],
        chosen_family: 0,
    };
    customize_draw_it(
        &mut case.game(),
        &mut case.system(),
        &case.port(),
        &picture_port_of(&case),
        &case.screen(),
        &choices,
    );
}

/// Desktops of the small width and others; ports no larger than the small desktop, wider,
/// taller and both, on either side of each limit; frames taller than fits, nearly too tall
/// and shorter, on either side of each limit, at places left of and above nought and not.
#[test]
fn col_child_center_matches_the_original() {
    const FRAME_HEIGHTS: [i16; 6] = [0x1cb, 0x1ca, 0x1c1, 0x1c0, 10, -5];
    const FRAME_PLACES: [[i16; 2]; 2] = [[13, 29], [-7, -19]];
    const PORT_SIZES: [[i16; 2]; 5] = [
        [0x280, 0x1e0],
        [0x281, 0x1e0],
        [0x280, 0x1e1],
        [0x300, 0x200],
        [0, 0],
    ];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for desktop_width in [0x280i16, 0x281, 0x27f, 1024] {
            for [port_width, port_height] in PORT_SIZES {
                for frame_height in FRAME_HEIGHTS {
                    for [left, top] in FRAME_PLACES {
                        cases.push(DrawnCase {
                            port_width,
                            inside: [left, top, left + 300, top + frame_height],
                            numbers: [port_height, desktop_width, 0, 0, 0, 0],
                            ..window
                        });
                    }
                }
            }
        }
    }
    assert_drawn_as_the_original("ColChild_Center", &cases, |case, _game, system| {
        let [port_height, desktop_width, ..] = case.numbers;
        system.desktop = desktop_of_width(desktop_width);
        let port = Port {
            height: port_height,
            ..case.port()
        };
        col_child_center(system, &port, &case.screen(), &case.frame());
        NO_NUMBERS
    });
}

/// The boxes of a dialog that asks for one choice, as the oracle's runner places them.
fn choice_boxes<const COUNT: usize>(case: &DrawnCase) -> [Rect; COUNT] {
    let inside = case.frame().rect;
    std::array::from_fn(|number| {
        let across = 3 * number as i16;
        let down = 5 * number as i16;
        Rect {
            left: inside.left + across,
            top: inside.top + down,
            right: inside.right + across,
            bottom: inside.bottom + down,
        }
    })
}

/// The dialog's own port, with the bounds the oracle's runner gives it.
fn choice_dialog_port(case: &DrawnCase) -> Port {
    Port {
        bounds: Rect {
            left: 1,
            top: 2,
            right: case.port_width,
            bottom: 99,
        },
        ..case.port()
    }
}

const MISC_EASIEST: usize = 165;
const MISC_IMMIGRATION: usize = 173;

/// Each level of difficulty, with two sets of names, in small letters that are shown in
/// capitals and in capitals.
///
/// Left out: levels before the first and past the last, for which the original reads a
/// colour from beside its list; the port refuses them.
#[test]
fn set_difficulty_draw_it_matches_the_original() {
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for level in 1..=5i16 {
            for [first_name, first_description] in [[26i16, 40], [0, 7]] {
                cases.push(DrawnCase {
                    numbers: [level, first_name, first_description, 0, 0, 0],
                    ..window
                });
            }
        }
    }
    assert_drawn_as_the_original("SetDifficulty_DrawIt", &cases, |case, game, system| {
        let [level, first_name, first_description, ..] = case.numbers;
        for number in 0..5 {
            game.difficulty_words[number] = first_name + number as i16;
            game.misc_words[MISC_EASIEST + number] = first_description + number as i16;
        }
        set_difficulty_draw_it(
            game,
            system,
            &choice_dialog_port(case),
            &picture_port_of(case),
            &case.screen(),
            &choice_boxes(case),
            level,
        );
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "SetDifficulty_DrawIt is asked for choice 6 of the 5")]
fn a_level_of_difficulty_past_the_last_is_refused() {
    let case = DrawnCase::PLAIN;
    set_difficulty_draw_it(
        &case.game(),
        &mut case.system(),
        &case.port(),
        &picture_port_of(&case),
        &case.screen(),
        &choice_boxes(&case),
        6,
    );
}

/// Each European power, with two sets of names and colours.
///
/// Left out: powers before the first and past the last, for which the original reads a
/// colour and a name from beside its lists; the port refuses them.
#[test]
fn set_nations_draw_it_matches_the_original() {
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for power in 1..=4i16 {
            for [first_name, first_description, first_color] in [[26i16, 40, 0x11], [0, 7, 0xfc]] {
                cases.push(DrawnCase {
                    numbers: [power, first_name, first_description, first_color, 0, 0],
                    ..window
                });
            }
        }
    }
    assert_drawn_as_the_original("SetNations_DrawIt", &cases, |case, game, system| {
        let [power, first_name, first_description, first_color, ..] = case.numbers;
        for number in 0..4 {
            game.nation_names[number] = first_name + number as i16;
            game.misc_words[MISC_IMMIGRATION + number] = first_description + number as i16;
            game.nation_colours[number] = (first_color + number as i16) as u8;
        }
        set_nations_draw_it(
            game,
            system,
            &choice_dialog_port(case),
            &picture_port_of(case),
            &case.screen(),
            &choice_boxes(case),
            power,
        );
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "SetNations_DrawIt is asked for choice 0 of the 4")]
fn a_power_before_the_first_is_refused() {
    let case = DrawnCase::PLAIN;
    set_nations_draw_it(
        &case.game(),
        &mut case.system(),
        &case.port(),
        &picture_port_of(&case),
        &case.screen(),
        &choice_boxes(&case),
        0,
    );
}

/// What the mouse is over at a look: a box, from one, or none.
const NOWHERE: i16 = 0;

/// The boxes the mouse is over at each look while a press on box `pressed` of `count` is
/// held: none, the box itself, another and no box, in each order that draws differently.
fn press_paths(pressed: i16, count: i16) -> [Vec<i16>; 10] {
    let other = pressed % count + 1;
    [
        vec![],
        vec![pressed],
        vec![other],
        vec![NOWHERE],
        vec![pressed, pressed],
        vec![pressed, NOWHERE, pressed],
        vec![NOWHERE, pressed, other],
        vec![other, pressed],
        vec![pressed, other, NOWHERE, other],
        vec![pressed, other, NOWHERE, pressed],
    ]
}

/// The most looks at the mouse a case can give after the place of a click.
const LOOKS_AFTER_A_CLICK: usize = 3;
/// Where the script of looks at the mouse begins in a case's `more`, after the box pressed
/// or after the place clicked.
const LOOKS_AFTER_A_PRESS_AT: usize = 1;
const LOOKS_AFTER_A_CLICK_AT: usize = 2;

/// A press or a click that `given` says, held while the mouse is at each of `places`, in
/// the case's `more` as the oracle's runner reads it.
fn press_case(
    window: DrawnCase,
    numbers: [i16; 6],
    given: &[i16],
    places: &[(i16, i16)],
) -> DrawnCase {
    let mut more = [0; 10];
    let looks: Vec<i16> = places.iter().flat_map(|&(x, y)| [x, y]).collect();
    let script = [&[places.len() as i16][..], &looks].concat();
    let given_and_script = [given, &script].concat();
    more[..given_and_script.len()].copy_from_slice(&given_and_script);
    DrawnCase {
        numbers,
        more,
        ..window
    }
}

fn pressed_box(case: &DrawnCase) -> i16 {
    case.more[0]
}

fn clicked_place(case: &DrawnCase) -> (i16, i16) {
    (case.more[0], case.more[1])
}

/// Holds the mouse's button for the looks the case gives from `script_at` on.
fn hold_the_button(system: &mut NotingSystem, case: &DrawnCase, script_at: usize) {
    let looks = case.more[script_at] as usize;
    let first = script_at + 1;
    let places = case.more[first..first + 2 * looks].chunks(2);
    system.mouse_looks = Some(places.map(|place| (place[0], place[1])).collect());
}

/// Each ground and terrain picture numbered by its place in the one table they make, from
/// nought, as the oracle's runner numbers them.
fn number_the_grounds_and_terrain(art: &mut MapArt) {
    number_pictures(&mut art.bases, 0);
    number_pictures(&mut art.terrain, art.bases.len() as i16);
}

/// Sheets on two surfaces, of the water picture's size, of none and of the most 16 bits
/// hold. Every ground and terrain picture is written, each marked by which cut it holds, so
/// that a picture cut into the wrong place shows.
#[test]
fn init_water_sprites_matches_the_original() {
    const SHEETS: [(u32, (i16, i16)); 3] = [
        (0x2200_0010, (0x280, 0x1e0)),
        (0, (0, 0)),
        (0x7fff_fff1, (i16::MAX, -1)),
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (surface, (width, height)) in SHEETS {
        oracle_input.extend(surface.to_le_bytes());
        oracle_input.extend(width.to_le_bytes());
        oracle_input.extend(height.to_le_bytes());

        let mut game = Game::blank();
        number_the_grounds_and_terrain(&mut game.map_art);
        game.sprite_sheet = Port {
            window: WindowRef(surface),
            ..Port::default()
        };
        let mut system = NotingSystem {
            pair: (width, height),
            marks_cut_pictures: true,
            ..noting_system(0)
        };
        init_water_sprites(&mut game, &mut system);
        let art = &game.map_art;
        for picture in art.bases.iter().chain(art.terrain.iter()) {
            ported_results.extend(area_bytes(&picture.bounds));
        }
        ported_results.extend(port_bytes(&game.sprite_sheet));
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original("init_water_sprites", &oracle_input, &ported_results);
}

/// The one way the edges are made: every edge picture is written, each marked by which
/// cut it holds, so that a picture cut into the wrong place shows.
#[test]
fn init_cloak_sprites_matches_the_original() {
    const UNUSED: u8 = 0;
    let mut game = Game::blank();
    number_the_grounds_and_terrain(&mut game.map_art);
    number_pictures(&mut game.map_art.edges, FIRST_EDGE_PICTURE);
    let mut system = NotingSystem {
        marks_cut_pictures: true,
        ..noting_system(0)
    };
    init_cloak_sprites(&mut game, &mut system);
    let mut ported_results = Vec::new();
    for picture in &game.map_art.edges {
        ported_results.extend(area_bytes(&picture.bounds));
    }
    extend_with_calls(&mut ported_results, &system);
    assert_matches_original("init_cloak_sprites", &[UNUSED], &ported_results);
}

/// Every sheet the same size, on two surfaces and of two sizes, with every picture of the
/// game's table and every edge picture written, each marked by which cut it holds, so that
/// a picture cut into the wrong place shows. The calls are compared a stretch at a time.
#[test]
fn init_sprites_matches_the_original() {
    const SHEETS: [(u32, (i16, i16)); 2] = [(0x2200_0010, (0x500, 0x1e0)), (0x7fff_fff1, (7, 3))];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (surface, size) in SHEETS {
        let run = || {
            let mut game = game_with_numbered_pictures(surface);
            let mut system = NotingSystem {
                pair: size,
                marks_cut_pictures: true,
                ..noting_system(0)
            };
            init_sprites(&mut game, &mut system);
            (game, system)
        };
        let calls_made = run().1.calls.len();
        for first_call in (0..=calls_made).step_by(NOTED_CALLS) {
            oracle_input.extend(surface.to_le_bytes());
            oracle_input.extend(size.0.to_le_bytes());
            oracle_input.extend(size.1.to_le_bytes());
            oracle_input.extend((first_call as i16).to_le_bytes());

            let (game, mut system) = run();
            for picture in pictures_of_the_table(&game).chain(&game.map_art.edges) {
                ported_results.extend(area_bytes(&picture.bounds));
            }
            ported_results.extend(game.terrain_colours);
            ported_results.extend(port_bytes(&game.sprite_sheet));
            system.calls.drain(..first_call);
            system.calls.truncate(NOTED_CALLS);
            extend_with_calls(&mut ported_results, &system);
        }
    }
    assert_matches_original("init_sprites", &oracle_input, &ported_results);
}

/// A game whose pictures are numbered by their place in the original's one table, and its
/// edge pictures from `FIRST_EDGE_PICTURE`, with the sprite sheet on `surface`.
fn game_with_numbered_pictures(surface: u32) -> Game {
    let mut game = Game::blank();
    let mut first_number = 0;
    let art = &mut game.map_art;
    for table in [
        &mut art.bases[..],
        &mut art.terrain[..],
        &mut art.overlays[..],
        &mut game.icon_sprites[..],
        &mut game.flag_art[..],
        std::slice::from_mut(&mut game.background_tile),
        std::slice::from_mut(&mut game.route_panel_sprite),
    ] {
        number_pictures(table, first_number);
        first_number += table.len() as i16;
    }
    number_pictures(&mut game.map_art.edges, FIRST_EDGE_PICTURE);
    game.sprite_sheet = Port {
        window: WindowRef(surface),
        ..Port::default()
    };
    game
}

/// The pictures of the original's one table, in its order.
fn pictures_of_the_table(game: &Game) -> impl Iterator<Item = &Sprite> {
    let art = &game.map_art;
    art.bases
        .iter()
        .chain(&art.terrain)
        .chain(&art.overlays)
        .chain(&game.icon_sprites)
        .chain(&game.flag_art)
        .chain([&game.background_tile, &game.route_panel_sprite])
}

/// The window about the game filled with bytes the pictures loaded can be told from. The
/// oracle finds each picture by the mark the stand-in leaves, and says how many pictures
/// past the logo it landed; the letters past the window's own follow them in the order
/// they are loaded.
#[test]
fn init_letter_sprites_matches_the_original() {
    const FILLS: [u8; 2] = [0x5a, 0xff];
    const LETTER_PICTURES_LOADED: i16 = 26;
    const FIRST_LETTER_PICTURE: i16 = 2000;
    let mut ported_results = Vec::new();
    for _ in FILLS {
        let mut system = noting_system(0);
        let mut pictures = AboutPictures::EMPTY;
        init_letter_sprites(&mut system, &mut pictures);
        let logo_place: i16 = if pictures.logo.bounds.left == 1000 {
            0
        } else {
            -1
        };
        ported_results.extend(logo_place.to_le_bytes());
        let mut letters_past_the_window = 0;
        for letter in 0..LETTER_PICTURES_LOADED {
            let number = FIRST_LETTER_PICTURE + letter;
            let held = pictures
                .letters
                .iter()
                .position(|picture| picture.bounds.left == number);
            let place = match held {
                Some(held) => held + 1,
                None => {
                    letters_past_the_window += 1;
                    LETTER_COUNT + letters_past_the_window
                }
            };
            ported_results.extend((place as i16).to_le_bytes());
        }
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original("init_letter_sprites", &FILLS, &ported_results);
}

/// Matches `oracle/groups/window_system.c`: where the mouse script starts in a drag's case.
const DRAG_LOOKS_AT: usize = 0;

/// Windows of a usual size, of no width or height and of less, and of one pixel; each with
/// the button let go at once, and held over the window's corners and edges, just past them
/// and back, along paths of at most four looks.
#[test]
fn drag_sprite_matches_the_original() {
    const SIZES: [(i16, i16); 5] = [(640, 480), (0, 30), (50, 0), (-1, 9), (1, 1)];
    let paths_in = |width: i16, height: i16| -> Vec<Vec<(i16, i16)>> {
        vec![
            vec![],
            vec![(10, 20)],
            vec![(0, 0), (width, height)],
            vec![(-1, 0), (0, -1), (width + 1, 0), (0, height + 1)],
            vec![(width, 0), (0, height), (500, 700)],
            vec![(3, 17), (-5, -6)],
        ]
    };
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for (index, (width, height)) in SIZES.into_iter().enumerate() {
            for path in paths_in(width, height) {
                let start = (7 + index as i16, 5 - index as i16);
                let picture_left = 0x60 + index as i16;
                let numbers = [width, height, start.0, start.1, picture_left, 0];
                cases.push(press_case(window, numbers, &[], &path));
            }
        }
    }

    assert_drawn_as_the_original("drag_sprite", &cases, |case, _, system| {
        let [_, _, x, y, picture_left, _] = case.numbers;
        let picture = Sprite {
            bounds: Rect {
                left: picture_left,
                ..Rect::default()
            },
            ..Sprite::EMPTY
        };
        hold_the_button(system, case, DRAG_LOOKS_AT);
        let window = game_window_sized_by(case);
        let (let_go_x, let_go_y) = drag_sprite(system, &window, &picture, x, y);
        [let_go_x, let_go_y]
    });
}

/// The window whose event is handled while a click is dragged over it.
const CLICKED_WINDOW_OBJECT: WindowRef = WindowRef(0x0031_2000);

/// The case's window, with a port as wide and as tall as its first two numbers.
fn game_window_sized_by(case: &DrawnCase) -> GameWindowParts {
    let [width, height, ..] = case.numbers;
    GameWindowParts {
        port: Port {
            width,
            height,
            ..case.port()
        },
        screen: case.screen(),
        table: EventTable::EMPTY,
        events: EventWindow::NOT_RUNNING,
        dialog: DialogWindow::default(),
        game: GameWindow::default(),
    }
}

/// Two windows of two sizes, each clicked at two places and dragged along paths that let
/// go at once, stay inside and leave.
#[test]
fn dispatch_click_matches_the_original() {
    const SIZES: [(i16, i16); 2] = [(640, 480), (40, 0)];
    const CLICKS: [(i16, i16); 2] = [(12, 34), (-3, 500)];
    let paths: [&[(i16, i16)]; 3] = [&[], &[(5, 6), (30, 0)], &[(700, 3), (-1, -1)]];
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for (width, height) in SIZES {
            for (x, y) in CLICKS {
                for path in paths {
                    let numbers = [width, height, 0, 0, 0, 0];
                    cases.push(press_case(window, numbers, &[x, y], path));
                }
            }
        }
    }

    assert_drawn_as_the_original("dispatch_click", &cases, |case, game, system| {
        game.event_window = CLICKED_WINDOW_OBJECT;
        hold_the_button(system, case, LOOKS_AFTER_A_CLICK_AT);
        let (x, y) = clicked_place(case);
        dispatch_click(game, system, &game_window_sized_by(case), x, y);
        [0, 0]
    });
}

#[test]
#[should_panic(expected = "dispatch_click drags a picture over no window")]
fn a_click_dragged_over_no_window_is_refused() {
    const BUTTON_IS_UP: u32 = 1;
    let case = DrawnCase::PLAIN;
    let mut system = noting_system(BUTTON_IS_UP);
    dispatch_click(
        &Game::blank(),
        &mut system,
        &game_window_sized_by(&case),
        1,
        2,
    );
}

/// Each window with each box of `count` pressed and none, each followed along each path of
/// at most `most_looks` looks.
fn presses(count: i16, most_looks: usize) -> Vec<(DrawnCase, i16, Vec<i16>)> {
    let mut presses = Vec::new();
    for window in drawn_windows() {
        for pressed in 0..=count {
            for path in press_paths(pressed, count) {
                if path.len() <= most_looks {
                    presses.push((window, pressed, path));
                }
            }
        }
    }
    presses
}

/// The dialog's object, as the window whose event is being handled.
const CHOICE_DIALOG_OBJECT: WindowRef = WindowRef(0x0030_1000);

fn choice_window_of(case: &DrawnCase) -> ChoiceWindowParts {
    ChoiceWindowParts {
        window: GameWindowParts {
            port: choice_dialog_port(case),
            screen: case.screen(),
            table: EventTable::EMPTY,
            events: EventWindow::NOT_RUNNING,
            dialog: DialogWindow::default(),
            game: GameWindow::default(),
        },
        accept_button: Button::default(),
        cancel_button: Button::default(),
        picture: picture_port_of(case),
    }
}

/// A place inside each level's box, from one, after a place outside them all.
const DIFFICULTY_PLACES: [(i16, i16); 6] = [
    (0, 0),
    (0x140, 0x80),
    (0x210, 0x80),
    (0x70, 0x160),
    (0x140, 0x160),
    (0x210, 0x160),
];
/// A place inside each power's box, from one, after a place outside them all.
const NATIONS_PLACES: [(i16, i16); 5] = [
    (0, 0),
    (0x130, 0x80),
    (0x200, 0x80),
    (0x130, 0x160),
    (0x200, 0x160),
];

/// The choice and the box last over before a press, varied, and whether the dialog is the
/// window whose event is being handled.
fn choice_of_one_numbers(variant: usize, is_the_event_window: bool) -> [i16; 6] {
    const CHOSEN: [i16; 3] = [2, 4, 1];
    const LAST_OVER: [i16; 3] = [7, 0, 3];
    [
        cycled(&CHOSEN, variant),
        cycled(&LAST_OVER, variant),
        i16::from(is_the_event_window),
        0,
        0,
        0,
    ]
}

/// Each press on each box and on none, each followed along each path.
fn choice_of_one_press_cases(places: &[(i16, i16)]) -> Vec<DrawnCase> {
    let count = places.len() as i16 - 1;
    let presses = presses(count, usize::MAX).into_iter().enumerate();
    presses
        .map(|(variant, (window, pressed, path))| {
            let path_places: Vec<_> = path.iter().map(|&over| places[over as usize]).collect();
            let numbers = choice_of_one_numbers(variant, true);
            press_case(window, numbers, &[pressed], &path_places)
        })
        .collect()
}

/// Each click on each box and on none, each followed along each path short enough; a
/// click on no box is made with no window's event being handled every other time.
fn choice_of_one_click_cases(places: &[(i16, i16)]) -> Vec<DrawnCase> {
    let count = places.len() as i16 - 1;
    let presses = presses(count, LOOKS_AFTER_A_CLICK).into_iter().enumerate();
    presses
        .map(|(variant, (window, clicked, path))| {
            let path_places: Vec<_> = path.iter().map(|&over| places[over as usize]).collect();
            let is_the_event_window = clicked != NOWHERE || variant % 2 == 0;
            let numbers = choice_of_one_numbers(variant, is_the_event_window);
            let (x, y) = places[clicked as usize];
            press_case(window, numbers, &[x, y], &path_places)
        })
        .collect()
}

fn choice_of_one(case: &DrawnCase) -> ChoiceOfOne {
    ChoiceOfOne {
        chosen: case.numbers[0],
        last_over: case.numbers[1],
    }
}

fn give_the_levels_their_texts(game: &mut Game) {
    for number in 0..5 {
        game.difficulty_words[number] = 26 + number as i16;
        game.misc_words[MISC_EASIEST + number] = 40 + number as i16;
    }
}

fn give_the_powers_their_texts(game: &mut Game) {
    for number in 0..4 {
        game.nation_names[number] = 26 + number as i16;
        game.misc_words[MISC_IMMIGRATION + number] = 40 + number as i16;
        game.nation_colours[number] = 0x11 + number as u8;
    }
}

fn make_the_case_the_event_window(game: &mut Game, case: &DrawnCase) {
    game.event_window = if case.numbers[2] != 0 {
        CHOICE_DIALOG_OBJECT
    } else {
        WindowRef::NONE
    };
}

/// The first level's stored texts are 26 and 40, as the runner sets them.
#[test]
fn set_difficulty_do_message_matches_the_original() {
    let cases = choice_of_one_press_cases(&DIFFICULTY_PLACES);
    assert_drawn_as_the_original("SetDifficulty_DoMessage", &cases, |case, game, system| {
        give_the_levels_their_texts(game);
        hold_the_button(system, case, LOOKS_AFTER_A_PRESS_AT);
        let mut choice = choice_of_one(case);
        set_difficulty_do_message(
            game,
            system,
            &choice_window_of(case),
            &choice_boxes(case),
            &mut choice,
            pressed_box(case),
        );
        [choice.last_over, choice.chosen]
    });
}

#[test]
fn set_difficulty_left_mouse_click_matches_the_original() {
    let cases = choice_of_one_click_cases(&DIFFICULTY_PLACES);
    assert_drawn_as_the_original(
        "SetDifficulty_LeftMouseClick",
        &cases,
        |case, game, system| {
            give_the_levels_their_texts(game);
            make_the_case_the_event_window(game, case);
            hold_the_button(system, case, LOOKS_AFTER_A_CLICK_AT);
            let mut choice = choice_of_one(case);
            let (x, y) = clicked_place(case);
            set_difficulty_left_mouse_click(
                game,
                system,
                &choice_window_of(case),
                &choice_boxes(case),
                &mut choice,
                x,
                y,
            );
            [choice.last_over, choice.chosen]
        },
    );
}

/// The first power's stored texts are 26 and 40 and its colour 0x11, as the runner sets
/// them.
#[test]
fn set_nations_do_message_matches_the_original() {
    let cases = choice_of_one_press_cases(&NATIONS_PLACES);
    assert_drawn_as_the_original("SetNations_DoMessage", &cases, |case, game, system| {
        give_the_powers_their_texts(game);
        hold_the_button(system, case, LOOKS_AFTER_A_PRESS_AT);
        let mut choice = choice_of_one(case);
        set_nations_do_message(
            game,
            system,
            &choice_window_of(case),
            &choice_boxes(case),
            &mut choice,
            pressed_box(case),
        );
        [choice.last_over, choice.chosen]
    });
}

#[test]
fn set_nations_left_mouse_click_matches_the_original() {
    let cases = choice_of_one_click_cases(&NATIONS_PLACES);
    assert_drawn_as_the_original("SetNations_LeftMouseClick", &cases, |case, game, system| {
        give_the_powers_their_texts(game);
        make_the_case_the_event_window(game, case);
        hold_the_button(system, case, LOOKS_AFTER_A_CLICK_AT);
        let mut choice = choice_of_one(case);
        let (x, y) = clicked_place(case);
        set_nations_left_mouse_click(
            game,
            system,
            &choice_window_of(case),
            &choice_boxes(case),
            &mut choice,
            x,
            y,
        );
        [choice.last_over, choice.chosen]
    });
}

#[test]
#[should_panic(expected = "SetDifficulty_DoMessage is pressed on box 6 of the 5")]
fn a_press_past_the_levels_is_refused() {
    let case = DrawnCase::PLAIN;
    set_difficulty_do_message(
        &case.game(),
        &mut case.system(),
        &choice_window_of(&case),
        &choice_boxes(&case),
        &mut ChoiceOfOne::default(),
        6,
    );
}

#[test]
#[should_panic(expected = "SetNations_DoMessage is pressed on box -1 of the 4")]
fn a_press_before_the_powers_is_refused() {
    let case = DrawnCase::PLAIN;
    set_nations_do_message(
        &case.game(),
        &mut case.system(),
        &choice_window_of(&case),
        &choice_boxes(&case),
        &mut ChoiceOfOne::default(),
        -1,
    );
}

#[test]
#[should_panic(expected = "SetDifficulty_LeftMouseClick presses box 1 of no window")]
fn a_click_on_a_level_of_no_window_is_refused() {
    let case = DrawnCase::PLAIN;
    let (x, y) = DIFFICULTY_PLACES[1];
    set_difficulty_left_mouse_click(
        &case.game(),
        &mut case.system(),
        &choice_window_of(&case),
        &choice_boxes(&case),
        &mut ChoiceOfOne::default(),
        x,
        y,
    );
}

#[test]
#[should_panic(expected = "SetNations_LeftMouseClick presses box 4 of no window")]
fn a_click_on_a_power_of_no_window_is_refused() {
    let case = DrawnCase::PLAIN;
    let (x, y) = NATIONS_PLACES[4];
    set_nations_left_mouse_click(
        &case.game(),
        &mut case.system(),
        &choice_window_of(&case),
        &choice_boxes(&case),
        &mut ChoiceOfOne::default(),
        x,
        y,
    );
}

/// Each press or click that `given` makes of the box pressed and its place, on each box and
/// on none, each followed along each path of at most `most_looks` looks, with the boxes
/// chosen, the family chosen in and the box last over before it varied. Box b's place is
/// its lower right corner, which the boxes before it do not reach; the place outside them
/// all is past the last.
fn customize_cases(
    given: impl Fn(i16, (i16, i16)) -> Vec<i16>,
    most_looks: usize,
) -> Vec<DrawnCase> {
    const CHOSEN: [[i16; 4]; 4] = [[0, 3, 6, 9], [2, 5, 8, 11], [1, 4, 7, 10], [0, 1, 11, 11]];
    const CHOSEN_FAMILY: [i16; 3] = [0, 3, -1];
    const LAST_OVER: [i16; 3] = [0, 5, 12];
    let presses = presses(CUSTOMIZE_BOX_COUNT as i16, most_looks)
        .into_iter()
        .enumerate();
    presses
        .map(|(variant, (window, pressed, path))| {
            let [.., right, bottom] = window.inside;
            let place_of = |over: i16| match over {
                NOWHERE => (right + 100, bottom + 100),
                _ => (right + 3 * (over - 1), bottom + 5 * (over - 1)),
            };
            let places: Vec<_> = path.iter().map(|&over| place_of(over)).collect();
            let [first, second, third, fourth] = cycled(&CHOSEN, variant);
            let numbers = [
                first,
                second,
                third,
                fourth,
                cycled(&CHOSEN_FAMILY, variant),
                cycled(&LAST_OVER, variant),
            ];
            press_case(window, numbers, &given(pressed, place_of(pressed)), &places)
        })
        .collect()
}

fn customize_state_of(case: &DrawnCase) -> CustomizeState {
    let [first, second, third, fourth, chosen_family, last_over] = case.numbers;
    CustomizeState {
        last_over: [last_over; 4],
        chosen_boxes: [first, second, third, fourth],
        chosen_family,
    }
}

/// The boxes last over and chosen, and the family chosen in, as the runner writes them.
fn customize_state_bytes(state: &CustomizeState) -> Vec<u8> {
    state
        .last_over
        .iter()
        .chain(&state.chosen_boxes)
        .chain([&state.chosen_family])
        .flat_map(|number| number.to_le_bytes())
        .collect()
}

#[test]
fn customize_do_message_matches_the_original() {
    let cases = customize_cases(|pressed, _| vec![pressed], usize::MAX);
    assert_drawn_with_more_as_the_original("Customize_DoMessage", &cases, |case, game, system| {
        let mut state = customize_state_of(case);
        hold_the_button(system, case, LOOKS_AFTER_A_PRESS_AT);
        customize_do_message(
            game,
            system,
            &choice_window_of(case),
            &choice_boxes(case),
            &mut state,
            pressed_box(case),
        );
        (NO_NUMBERS, customize_state_bytes(&state))
    });
}

#[test]
fn customize_left_mouse_click_matches_the_original() {
    let cases = customize_cases(|_, (x, y)| vec![x, y], LOOKS_AFTER_A_CLICK);
    assert_drawn_with_more_as_the_original(
        "Customize_LeftMouseClick",
        &cases,
        |case, game, system| {
            let mut state = customize_state_of(case);
            game.event_window = CHOICE_DIALOG_OBJECT;
            hold_the_button(system, case, LOOKS_AFTER_A_CLICK_AT);
            let (x, y) = clicked_place(case);
            customize_left_mouse_click(
                game,
                system,
                &choice_window_of(case),
                &choice_boxes(case),
                &mut state,
                x,
                y,
            );
            (NO_NUMBERS, customize_state_bytes(&state))
        },
    );
}

#[test]
#[should_panic(expected = "Customize_LeftMouseClick looks for the boxes of no window")]
fn a_customizing_click_of_no_window_is_refused() {
    let case = DrawnCase::PLAIN;
    customize_left_mouse_click(
        &mut case.game(),
        &mut case.system(),
        &choice_window_of(&case),
        &choice_boxes(&case),
        &mut CustomizeState::default(),
        0,
        0,
    );
}

#[test]
#[should_panic(expected = "Customize_DoMessage is pressed on box 13 of the 12")]
fn a_press_past_the_customizing_boxes_is_refused() {
    let case = DrawnCase::PLAIN;
    customize_do_message(
        &mut case.game(),
        &mut case.system(),
        &choice_window_of(&case),
        &choice_boxes(&case),
        &mut CustomizeState::default(),
        13,
    );
}

const FOCUS_ROUTINES: [(&str, FocusRoutine); 33] = [
    ("controls_invalidate", |system, controls, _, window| {
        controls_invalidate(system, controls, window)
    }),
    (
        "DialogWin_SetDefaultControlFocus",
        dialog_win_set_default_control_focus,
    ),
    ("win_show_and_focus_1008_dbda", win_show_and_focus_1008_dbda),
    ("win_show_and_focus_1010_2e7f", win_show_and_focus_1010_2e7f),
    ("win_show_and_focus_1010_e4ff", win_show_and_focus_1010_e4ff),
    ("win_show_and_focus_1010_ecec", win_show_and_focus_1010_ecec),
    ("win_show_and_focus_1020_aedb", win_show_and_focus_1020_aedb),
    ("win_show_and_focus_1030_ecf6", win_show_and_focus_1030_ecf6),
    ("win_show_and_focus_1038_8aec", win_show_and_focus_1038_8aec),
    ("win_show_and_focus_1038_e279", win_show_and_focus_1038_e279),
    ("win_show_and_focus_1040_ac70", win_show_and_focus_1040_ac70),
    ("win_show_and_focus_1040_b052", win_show_and_focus_1040_b052),
    ("win_show_and_focus_1048_d8f7", win_show_and_focus_1048_d8f7),
    ("win_show_and_focus_1048_e7ca", win_show_and_focus_1048_e7ca),
    ("win_show_and_focus_1050_911f", win_show_and_focus_1050_911f),
    ("win_show_and_focus_1050_94ab", win_show_and_focus_1050_94ab),
    ("win_show_and_focus_1058_bc47", win_show_and_focus_1058_bc47),
    ("win_show_and_focus_1058_c4df", win_show_and_focus_1058_c4df),
    ("win_show_and_focus_1060_6b25", win_show_and_focus_1060_6b25),
    ("win_show_and_focus_1060_8ae2", win_show_and_focus_1060_8ae2),
    ("win_take_focus", win_take_focus),
    ("show_window_1008_d117", show_window_1008_d117),
    ("show_window_1010_2af0", show_window_1010_2af0),
    ("show_window_1010_e404", show_window_1010_e404),
    ("show_window_1020_ac0e", show_window_1020_ac0e),
    ("show_window_1030_e611", show_window_1030_e611),
    ("show_window_1038_885c", show_window_1038_885c),
    ("show_window_1040_a79d", show_window_1040_a79d),
    ("show_window_1048_dd42", show_window_1048_dd42),
    ("show_window_1050_8bc8", show_window_1050_8bc8),
    ("show_window_1058_bc28", show_window_1058_bc28),
    ("show_window_1060_612a", show_window_1060_612a),
    ("show_window_1060_87b1", show_window_1060_87b1),
];

#[test]
fn each_routine_that_gives_a_control_the_keyboard_matches_the_original() {
    for (routine, ported_routine) in FOCUS_ROUTINES {
        assert_focus_matches(routine, ported_routine);
    }
}

const THUNKS: [(&str, Thunk); 293] = [
    ("win_disable_1010_e459", |system, objects, _| {
        win_disable_1010_e459(system, &mut objects.screen);
        nothing()
    }),
    ("MSDoAllTasks_1010_e5bd", |system, _, _| {
        msdo_all_tasks_1010_e5bd(system);
        nothing()
    }),
    ("win_enable_1010_e4d4", |system, objects, _| {
        win_enable_1010_e4d4(system, &mut objects.screen);
        nothing()
    }),
    ("MSDoAllTasks_1008_ce3f", |system, _, _| {
        msdo_all_tasks_1008_ce3f(system);
        nothing()
    }),
    ("MSDoAllTasks_1048_d701", |system, _, _| {
        msdo_all_tasks_1048_d701(system);
        nothing()
    }),
    ("MSDoAllTasks_1050_8be7", |system, _, _| {
        msdo_all_tasks_1050_8be7(system);
        nothing()
    }),
    ("MSHideWindow_of_1050_8cd8", |system, objects, _| {
        mshide_window_of_1050_8cd8(system, &objects.screen);
        nothing()
    }),
    ("call_message_pump", |system, _, _| {
        call_message_pump(system);
        nothing()
    }),
    ("MSDoAllTasks_1010_2a54", |system, _, _| {
        msdo_all_tasks_1010_2a54(system);
        nothing()
    }),
    ("MSDoAllTasks_1058_bc15", |system, _, _| {
        msdo_all_tasks_1058_bc15(system);
        nothing()
    }),
    ("MSHideWindow_of_1048_d4d5", |system, objects, _| {
        mshide_window_of_1048_d4d5(system, &objects.screen);
        nothing()
    }),
    ("MSWaitTicks_1048_dbd6", |system, _, given| {
        mswait_ticks_1048_dbd6(system, given.numbers[0]);
        nothing()
    }),
    ("win_center_1050_851f", |system, objects, _| {
        win_center_1050_851f(system, &objects.screen);
        nothing()
    }),
    ("MSDoAllTasks_1030_e5fe", |system, _, _| {
        msdo_all_tasks_1030_e5fe(system);
        nothing()
    }),
    ("MSDoAllTasks_1038_e2a2", |system, _, _| {
        msdo_all_tasks_1038_e2a2(system);
        nothing()
    }),
    ("MSDoAllTasks_1040_ac99", |system, _, _| {
        msdo_all_tasks_1040_ac99(system);
        nothing()
    }),
    ("MSDoAllTasks_1060_6149", |system, _, _| {
        msdo_all_tasks_1060_6149(system);
        nothing()
    }),
    ("MSDoTask_1030_e630", |system, _, _| {
        number(msdo_task_1030_e630(system))
    }),
    ("MSFlushInput_1008_cefc", |system, _, _| {
        msflush_input_1008_cefc(system);
        nothing()
    }),
    ("MSHideWindow_of_1030_e647", |system, objects, _| {
        mshide_window_of_1030_e647(system, &objects.screen);
        nothing()
    }),
    ("MSWaitTicks_1010_e5f6", |system, _, given| {
        mswait_ticks_1010_e5f6(system, given.numbers[0]);
        nothing()
    }),
    ("win_center_1030_e5d9", |system, objects, _| {
        win_center_1030_e5d9(system, &objects.screen);
        nothing()
    }),
    ("win_hide_1008_d0bc", |system, objects, _| {
        win_hide_1008_d0bc(system, &objects.screen);
        nothing()
    }),
    ("win_set_focus", |system, objects, _| {
        win_set_focus(system, &objects.screen);
        nothing()
    }),
    ("win_show", |system, objects, _| {
        win_show(system, &objects.screen);
        nothing()
    }),
    ("MSDoAllTasks_1020_ac2d", |system, _, _| {
        msdo_all_tasks_1020_ac2d(system);
        nothing()
    }),
    ("MSDoAllTasks_1060_86b6", |system, _, _| {
        msdo_all_tasks_1060_86b6(system);
        nothing()
    }),
    ("MSDoTask_1010_2b2a", |system, _, _| {
        number(msdo_task_1010_2b2a(system))
    }),
    ("MSDoTask_1040_a7f5", |system, _, _| {
        number(msdo_task_1040_a7f5(system))
    }),
    ("MSDoTask_1048_db08", |system, _, _| {
        number(msdo_task_1048_db08(system))
    }),
    ("MSDoTask_1050_8d23", |system, _, _| {
        number(msdo_task_1050_8d23(system))
    }),
    ("MSFlushInput_1060_6713", |system, _, _| {
        msflush_input_1060_6713(system);
        nothing()
    }),
    ("MSGetTicks_1008_cee5", |system, _, _| {
        number(msget_ticks_1008_cee5(system))
    }),
    ("MSGetTicks_1010_2bbf", |system, _, _| {
        number(msget_ticks_1010_2bbf(system))
    }),
    ("MSGetTicks_1040_aaa0", |system, _, _| {
        number(msget_ticks_1040_aaa0(system))
    }),
    ("MSGetTicks_1060_87d0", |system, _, _| {
        number(msget_ticks_1060_87d0(system))
    }),
    ("MSHideWindow_of_1010_2b41", |system, objects, _| {
        mshide_window_of_1010_2b41(system, &objects.screen);
        nothing()
    }),
    ("MSHideWindow_of_1040_a80c", |system, objects, _| {
        mshide_window_of_1040_a80c(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1010_eb8f", |system, objects, _| {
        msset_focus_of_1010_eb8f(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1048_e0cd", |system, objects, _| {
        msset_focus_of_1048_e0cd(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1010_29c1", |system, objects, _| {
        msshow_window_of_1010_29c1(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1050_8ff2", |system, objects, _| {
        msshow_window_of_1050_8ff2(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1060_8623", |system, objects, _| {
        msshow_window_of_1060_8623(system, &objects.screen);
        nothing()
    }),
    ("dialog_dispose_window_1050_906a", |system, objects, _| {
        dialog_dispose_window_1050_906a(system, &mut objects.screen);
        nothing()
    }),
    ("win_center_1008_dacd", |system, objects, _| {
        win_center_1008_dacd(system, &objects.screen);
        nothing()
    }),
    ("win_center_1010_299c", |system, objects, _| {
        win_center_1010_299c(system, &objects.screen);
        nothing()
    }),
    ("win_center_1020_abcb", |system, objects, _| {
        win_center_1020_abcb(system, &objects.screen);
        nothing()
    }),
    ("win_center_1040_a778", |system, objects, _| {
        win_center_1040_a778(system, &objects.screen);
        nothing()
    }),
    ("win_center_1048_d80b", |system, objects, _| {
        win_center_1048_d80b(system, &objects.screen);
        nothing()
    }),
    ("win_center_1060_60e7", |system, objects, _| {
        win_center_1060_60e7(system, &objects.screen);
        nothing()
    }),
    ("win_disable_1050_8c93", |system, objects, _| {
        win_disable_1050_8c93(system, &mut objects.screen);
        nothing()
    }),
    ("win_enable_1050_82e1", |system, objects, _| {
        win_enable_1050_82e1(system, &mut objects.screen);
        nothing()
    }),
    ("MSDoAllTasks_1038_887b", |system, _, _| {
        msdo_all_tasks_1038_887b(system);
        nothing()
    }),
    ("MSDoTask_1060_87e7", |system, _, _| {
        number(msdo_task_1060_87e7(system))
    }),
    ("MSDoTask_1060_add3", |system, _, _| {
        number(msdo_task_1060_add3(system))
    }),
    ("MSFlushInput_1010_e5aa", |system, _, _| {
        msflush_input_1010_e5aa(system);
        nothing()
    }),
    ("MSFlushInput_1050_8d10", |system, _, _| {
        msflush_input_1050_8d10(system);
        nothing()
    }),
    ("MSFlushInput_1058_bba6", |system, _, _| {
        msflush_input_1058_bba6(system);
        nothing()
    }),
    ("MSGetTicks_1050_8cf9", |system, _, _| {
        number(msget_ticks_1050_8cf9(system))
    }),
    ("MSHideWindow_of_1010_eb6e", |system, objects, _| {
        mshide_window_of_1010_eb6e(system, &objects.screen);
        nothing()
    }),
    ("MSHideWindow_of_1020_ac40", |system, objects, _| {
        mshide_window_of_1020_ac40(system, &objects.screen);
        nothing()
    }),
    ("MSHideWindow_of_1060_691b", |system, objects, _| {
        mshide_window_of_1060_691b(system, &objects.screen);
        nothing()
    }),
    ("MSHideWindow_of_1060_87fe", |system, objects, _| {
        mshide_window_of_1060_87fe(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1008_d136", |system, objects, _| {
        msset_focus_of_1008_d136(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1038_e53e", |system, objects, _| {
        msset_focus_of_1038_e53e(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1040_b07b", |system, objects, _| {
        msset_focus_of_1040_b07b(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1050_954c", |system, objects, _| {
        msset_focus_of_1050_954c(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1058_c508", |system, objects, _| {
        msset_focus_of_1058_c508(system, &objects.screen);
        nothing()
    }),
    ("MSSetWinTitle_of_1008_dbb3", |system, objects, given| {
        msset_win_title_of_1008_dbb3(system, &objects.screen, given.title);
        nothing()
    }),
    ("MSSetWinTitle_of_1010_edd2", |system, objects, given| {
        msset_win_title_of_1010_edd2(system, &objects.screen, given.title);
        nothing()
    }),
    ("MSSetWinTitle_of_1038_e517", |system, objects, given| {
        msset_win_title_of_1038_e517(system, &objects.screen, given.title);
        nothing()
    }),
    ("MSSetWinTitle_of_1058_c555", |system, objects, given| {
        msset_win_title_of_1058_c555(system, &objects.screen, given.title);
        nothing()
    }),
    ("MSShowWindow_of_1010_f0a0", |system, objects, _| {
        msshow_window_of_1010_f0a0(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1020_b106", |system, objects, _| {
        msshow_window_of_1020_b106(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1030_ef7f", |system, objects, _| {
        msshow_window_of_1030_ef7f(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1038_8c1b", |system, objects, _| {
        msshow_window_of_1038_8c1b(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1040_b3ca", |system, objects, _| {
        msshow_window_of_1040_b3ca(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1048_ecce", |system, objects, _| {
        msshow_window_of_1048_ecce(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1058_c6e8", |system, objects, _| {
        msshow_window_of_1058_c6e8(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1060_6ce9", |system, objects, _| {
        msshow_window_of_1060_6ce9(system, &objects.screen);
        nothing()
    }),
    ("MSWaitTicks_1010_2d59", |system, _, given| {
        mswait_ticks_1010_2d59(system, given.numbers[0]);
        nothing()
    }),
    ("MSWaitTicks_1020_a9c5", |system, _, given| {
        mswait_ticks_1020_a9c5(system, given.numbers[0]);
        nothing()
    }),
    ("MSWaitTicks_1038_8927", |system, _, given| {
        mswait_ticks_1038_8927(system, given.numbers[0]);
        nothing()
    }),
    ("MSWaitTicks_1038_e2f1", |system, _, given| {
        mswait_ticks_1038_e2f1(system, given.numbers[0]);
        nothing()
    }),
    ("dialog_dispose_window_1010_ef10", |system, objects, _| {
        dialog_dispose_window_1010_ef10(system, &mut objects.screen);
        nothing()
    }),
    ("Screen_dtor", |system, objects, _| {
        screen_dtor(system, &mut objects.screen);
        nothing()
    }),
    ("EventWin_dtor_1008_d632", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1008_d632(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1008_e575", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1008_e575(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("GameWin_dtor_1008_d965", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1008_d965)
    }),
    ("DebugWin_dtor", |system, objects, _| {
        end_game_window(system, objects, debug_win_dtor)
    }),
    ("ColChild_dtor_1008_e972", |system, objects, given| {
        end_child_window(system, objects, given, |s, c, w, a| {
            col_child_dtor_1008_e972(s, c, w, a)
        })
    }),
    ("ColChild_dtor_1048_eb4a", |system, objects, given| {
        end_child_window(system, objects, given, |s, c, w, a| {
            col_child_dtor_1048_eb4a(s, c, w, a)
        })
    }),
    ("StatWin_dtor", |system, objects, given| {
        end_child_window(system, objects, given, |s, c, child, a| {
            let mut window = StatWindowParts {
                child: *child,
                picture: picture_on(STAT_PICTURE_SURFACE),
            };
            stat_win_dtor(s, c, &mut window, a);
            *child = window.child;
        })
    }),
    ("MapWin_dtor", |system, objects, given| {
        end_child_window(system, objects, given, |s, c, w, a| {
            map_win_dtor(s, c, w, a)
        })
    }),
    ("SetDifficulty_dtor", |system, objects, given| {
        end_choice_window(system, objects, given, set_difficulty_dtor)
    }),
    ("SetNations_dtor", |system, objects, given| {
        end_choice_window(system, objects, given, set_nations_dtor)
    }),
    ("Customize_dtor", |system, objects, given| {
        end_choice_window(system, objects, given, customize_dtor)
    }),
    ("EuropeWin_dtor", end_europe_window),
    ("ColonyWin_dtor", end_colony_window),
    ("CDControlWin_dtor", end_music_panel),
    ("PediaWin_dtor", end_pedia_window),
    ("ReportWin_dtor", end_report_window),
    ("ReportWin_Done", |system, objects, given| {
        close_report_with(
            system,
            objects,
            given,
            true,
            |game, system, controls, report| {
                report_win_done(game, system, controls, report);
                0
            },
        )
    }),
    ("ReportWin_OnOKClick", |system, objects, given| {
        close_report_with(
            system,
            objects,
            given,
            false,
            |game, system, controls, report| {
                report_win_on_okclick(game, system, controls, report);
                0
            },
        )
    }),
    ("ReportWin_LeftMouseClick", |system, objects, given| {
        close_report_with(
            system,
            objects,
            given,
            false,
            |game, system, controls, report| {
                report_win_left_mouse_click(game, system, controls, report);
                0
            },
        )
    }),
    (
        "ReportWin_OnTradeRouteExtraClick",
        |system, objects, given| {
            close_report_with(
                system,
                objects,
                given,
                true,
                |game, system, controls, report| {
                    report_win_on_trade_route_extra_click(game, system, controls, report);
                    0
                },
            )
        },
    ),
    ("ReportWin_Close", |system, objects, given| {
        close_report_with(system, objects, given, false, report_win_close)
    }),
    ("label_remove_label", remove_colony_label),
    ("europe_remove_label", remove_europe_label),
    ("CloseBackdrop", close_desktop_backdrop),
    ("OpenBackdrop", open_desktop_backdrop),
    ("MiniWin_dtor", |system, objects, given| {
        let menu = objects.menu;
        end_child_window(system, objects, given, |s, c, child, a| {
            let mut window = MiniWindowObject {
                child: *child,
                menu,
            };
            mini_win_dtor(s, c, &mut window, a);
            *child = window.child;
        })
    }),
    ("SuperWin_GoAway", |system, objects, _| {
        let mut window = SuperWindowParts {
            window: GameWindowParts {
                screen: Screen {
                    window: WindowRef(SHOWN_OVER_DESKTOP),
                    ..Screen::default()
                },
                ..game_window_of(objects)
            },
            backdrop_screen: objects.screen,
            backdrop_table: EventTable::EMPTY,
            backdrop_events: EventWindow::NOT_RUNNING,
            saved_colors: std::array::from_fn(|place| place as u8),
        };
        super_win_go_away(system, &mut window);
        objects.screen = window.backdrop_screen;
        nothing()
    }),
    ("SuperWin_dtor", |system, objects, given| {
        let mut game = Game::blank();
        game.is_super_window_open = given.numbers[0] != 0;
        let mut window = SuperWindowParts {
            window: game_window_of(objects),
            backdrop_screen: Screen {
                window: WindowRef(given.long_number),
                ..Screen::default()
            },
            backdrop_table: EventTable::EMPTY,
            backdrop_events: EventWindow::NOT_RUNNING,
            saved_colors: [0; GAME_COLOR_BYTES],
        };
        super_win_dtor(system, &mut game, &mut window);
        keep_game_window(objects, &window.window);
        number(i16::from(game.is_super_window_open))
    }),
    ("EventWin_dtor_1010_2a99", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1010_2a99(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("EventWin_dtor_1010_ef7a", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1010_ef7a(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("EventWin_dtor_1020_b088", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1020_b088(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("EventWin_dtor_1030_f251", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1030_f251(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("EventWin_dtor_1038_8f42", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1038_8f42(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("EventWin_dtor_1040_b373", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1040_b373(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("EventWin_dtor_1048_eba8", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1048_eba8(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("EventWin_dtor_1050_9013", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1050_9013(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("EventWin_dtor_1058_c7d8", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1058_c7d8(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("EventWin_dtor_1060_6fec", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1060_6fec(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("EventWin_dtor_1060_86fb", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1060_86fb(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("EventWin_dtor_1068_e618", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        event_win_dtor_1068_e618(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1010_2ff3", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1010_2ff3(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1010_ec36", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1010_ec36(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1020_adff", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1020_adff(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1030_f115", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1030_f115(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1038_902c", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1038_902c(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1040_b00f", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1040_b00f(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1048_e714", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1048_e714(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1050_9260", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1050_9260(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1058_c5ef", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1058_c5ef(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1060_70d6", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1060_70d6(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1060_8a9f", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1060_8a9f(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("DialogWin_dtor_1068_e30c", |system, objects, _| {
        let mut table = EventTable::EMPTY;
        dialog_win_dtor_1068_e30c(system, &mut objects.screen, &mut table);
        nothing()
    }),
    ("GameWin_dtor_1010_2daa", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1010_2daa)
    }),
    ("GameWin_dtor_1010_e273", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1010_e273)
    }),
    ("GameWin_dtor_1020_aac1", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1020_aac1)
    }),
    ("GameWin_dtor_1030_ee89", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1030_ee89)
    }),
    ("GameWin_dtor_1038_8f99", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1038_8f99)
    }),
    ("GameWin_dtor_1040_a719", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1040_a719)
    }),
    ("GameWin_dtor_1048_dbef", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1048_dbef)
    }),
    ("GameWin_dtor_1050_8044", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1050_8044)
    }),
    ("GameWin_dtor_1058_bfc1", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1058_bfc1)
    }),
    ("GameWin_dtor_1060_7043", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1060_7043)
    }),
    ("GameWin_dtor_1060_8752", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1060_8752)
    }),
    ("GameWin_dtor_1068_d6cb", |system, objects, _| {
        end_game_window(system, objects, game_win_dtor_1068_d6cb)
    }),
    ("dialog_dispose_window_1020_af04", |system, objects, _| {
        dialog_dispose_window_1020_af04(system, &mut objects.screen);
        nothing()
    }),
    ("dialog_dispose_window_1040_b09c", |system, objects, _| {
        dialog_dispose_window_1040_b09c(system, &mut objects.screen);
        nothing()
    }),
    ("dialog_dispose_window_1048_e895", |system, objects, _| {
        dialog_dispose_window_1048_e895(system, &mut objects.screen);
        nothing()
    }),
    ("dialog_dispose_window_1058_c529", |system, objects, _| {
        dialog_dispose_window_1058_c529(system, &mut objects.screen);
        nothing()
    }),
    ("dialog_dispose_window_1060_6c08", |system, objects, _| {
        dialog_dispose_window_1060_6c08(system, &mut objects.screen);
        nothing()
    }),
    ("port_validate_rect", |system, objects, given| {
        port_validate_rect(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1008_eba9", |system, objects, given| {
        port_validate_rect_1008_eba9(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1010_3157", |system, objects, given| {
        port_validate_rect_1010_3157(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1010_edab", |system, objects, given| {
        port_validate_rect_1010_edab(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1020_b0df", |system, objects, given| {
        port_validate_rect_1020_b0df(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1030_ed3c", |system, objects, given| {
        port_validate_rect_1030_ed3c(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1038_8b15", |system, objects, given| {
        port_validate_rect_1038_8b15(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1038_e582", |system, objects, given| {
        port_validate_rect_1038_e582(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1040_b27d", |system, objects, given| {
        port_validate_rect_1040_b27d(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1050_94d4", |system, objects, given| {
        port_validate_rect_1050_94d4(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1058_c6c1", |system, objects, given| {
        port_validate_rect_1058_c6c1(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1060_6b4e", |system, objects, given| {
        port_validate_rect_1060_6b4e(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1060_b0a8", |system, objects, given| {
        port_validate_rect_1060_b0a8(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("win_center_1038_8837", |system, objects, _| {
        win_center_1038_8837(system, &objects.screen);
        nothing()
    }),
    ("win_center_1058_c020", |system, objects, _| {
        win_center_1058_c020(system, &objects.screen);
        nothing()
    }),
    ("win_center_1060_85fe", |system, objects, _| {
        win_center_1060_85fe(system, &objects.screen);
        nothing()
    }),
    ("win_disable_1008_d766", |system, objects, _| {
        win_disable_1008_d766(system, &mut objects.screen);
        nothing()
    }),
    ("win_enable_1008_d809", |system, objects, _| {
        win_enable_1008_d809(system, &mut objects.screen);
        nothing()
    }),
    ("win_enable_1060_6798", |system, objects, _| {
        win_enable_1060_6798(system, &mut objects.screen);
        nothing()
    }),
    ("win_set_back_color_1008_d60e", |system, objects, given| {
        win_set_back_color_1008_d60e(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_back_color_1010_2978", |system, objects, given| {
        win_set_back_color_1010_2978(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_back_color_1048_e152", |system, objects, given| {
        win_set_back_color_1048_e152(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_back_color_1050_8f5c", |system, objects, given| {
        win_set_back_color_1050_8f5c(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_back_color_1060_85da", |system, objects, given| {
        win_set_back_color_1060_85da(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_title", |system, objects, given| {
        win_set_title(system, &objects.screen, given.title);
        nothing()
    }),
    ("MSGetTextLength_1050_8391", |system, objects, given| {
        number(msget_text_length_1050_8391(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSGetTextLength_1058_be29", |system, objects, given| {
        number(msget_text_length_1058_be29(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSGetLineHeight_1050_834b", |system, objects, _| {
        number(msget_line_height_1050_834b(system, &objects.font))
    }),
    ("MSGetTextLength_1010_e2d2", |system, objects, given| {
        number(msget_text_length_1010_e2d2(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSIsWindowMinimized_of_1048_d8ad", |system, objects, _| {
        number(msis_window_minimized_of_1048_d8ad(system, &objects.screen))
    }),
    ("Screen_LButtonPressed", |system, objects, given| {
        number(screen_lbutton_pressed(
            system,
            &objects.screen,
            given.numbers[0] as i8,
            given.numbers[1] as i8,
            given.numbers[2] as i8,
        ))
    }),
    ("ctl_flag_clear", |system, objects, _| {
        ctl_flag_clear(system, &mut objects.button);
        nothing()
    }),
    ("ColChild_IsSmallDesktop", |system, _, _| {
        number(col_child_is_small_desktop(system))
    }),
    ("MSEnableItem_1048_e2dd", |system, objects, given| {
        msenable_item_1048_e2dd(
            system,
            &objects.menu,
            given.long_number,
            given.numbers[0] as i8,
        );
        nothing()
    }),
    ("MSGetTextLength_1060_6977", |system, objects, given| {
        number(msget_text_length_1060_6977(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSHideControl_1010_e54d", |system, objects, _| {
        mshide_control_1010_e54d(system, &objects.control);
        nothing()
    }),
    ("MSHideControl_1060_669f", |system, objects, _| {
        mshide_control_1060_669f(system, &objects.control);
        nothing()
    }),
    ("MSShowControl_1010_e574", |system, objects, _| {
        msshow_control_1010_e574(system, &objects.control);
        nothing()
    }),
    ("ctl_flag_set", |system, objects, _| {
        ctl_flag_set(system, &mut objects.button);
        nothing()
    }),
    ("win_set_icon_1060_61b9", |system, objects, given| {
        win_set_icon_1060_61b9(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("MSShowControl_1050_8459", |system, objects, _| {
        msshow_control_1050_8459(system, &objects.control);
        nothing()
    }),
    ("get_mouse_pos_for", |system, objects, _| {
        pair(get_mouse_pos_for(system, &objects.screen))
    }),
    ("win_set_icon_1058_b9ab", |system, objects, given| {
        win_set_icon_1058_b9ab(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("MSDeleteMenuItem_1008_d791", |system, objects, given| {
        msdelete_menu_item_1008_d791(system, &objects.menu, given.numbers[0], given.numbers[1]);
        nothing()
    }),
    ("MSDeleteMenuItem_1048_e2bb", |system, objects, given| {
        msdelete_menu_item_1048_e2bb(system, &objects.menu, given.numbers[0], given.numbers[1]);
        nothing()
    }),
    ("MSDeleteMenu_1060_8ff9", |system, objects, given| {
        msdelete_menu_1060_8ff9(system, objects.menu.handle, given.numbers[2] as u16);
        nothing()
    }),
    ("menu_append_item", |system, objects, given| {
        menu_append_item(
            system,
            objects.menu.handle,
            given.numbers[0] as u16,
            given.title,
        );
        nothing()
    }),
    ("submenu_append_item", |system, objects, given| {
        submenu_append_item(
            system,
            &objects.menu,
            given.numbers[0],
            given.numbers[1],
            given.title,
            given.numbers[2] as u16,
        );
        nothing()
    }),
    ("MSEnableItem_1008_cec2", |system, objects, given| {
        msenable_item_1008_cec2(
            system,
            &objects.menu,
            given.long_number,
            given.numbers[0] as i8,
        );
        nothing()
    }),
    ("MSGetTextLength_1038_8713", |system, objects, given| {
        number(msget_text_length_1038_8713(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSGetTextLength_1040_44a9", |system, objects, given| {
        number(msget_text_length_1040_44a9(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSGetTextLength_1040_a8dd", |system, objects, given| {
        number(msget_text_length_1040_a8dd(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSGetTextLength_1048_dc4e", |system, objects, given| {
        number(msget_text_length_1048_dc4e(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSIsWindowMinimized_of_1060_67e4", |system, objects, _| {
        number(msis_window_minimized_of_1060_67e4(system, &objects.screen))
    }),
    ("MSShowControl_1058_c26f", |system, objects, _| {
        msshow_control_1058_c26f(system, &objects.control);
        nothing()
    }),
    ("MSShowControl_1060_68a5", |system, objects, _| {
        msshow_control_1060_68a5(system, &objects.control);
        nothing()
    }),
    ("Screen_ShiftKeyPressed", |system, _, _| {
        number(screen_shift_key_pressed(system))
    }),
    ("get_mouse_pos_for_1050_8f2b", |system, objects, _| {
        pair(get_mouse_pos_for_1050_8f2b(system, &objects.screen))
    }),
    ("scroll_get_range_ex_1060_adea", |system, objects, _| {
        pair(scroll_get_range_ex_1060_adea(system, &objects.screen))
    }),
    ("scroll_get_range_ex_1060_ae1d", |system, objects, _| {
        pair(scroll_get_range_ex_1060_ae1d(system, &objects.screen))
    }),
    ("submenu_of_1038_e55f", |system, objects, given| {
        number(submenu_of_1038_e55f(
            system,
            &objects.menu,
            given.numbers[0],
        ))
    }),
    ("submenu_of_1048_e8c1", |system, objects, given| {
        number(submenu_of_1048_e8c1(
            system,
            &objects.menu,
            given.numbers[0],
        ))
    }),
    ("submenu_of_1060_a938", |system, objects, given| {
        number(submenu_of_1060_a938(
            system,
            &objects.menu,
            given.numbers[0],
        ))
    }),
    ("win_set_drag_height_1048_d714", |system, objects, given| {
        win_set_drag_height_1048_d714(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_drag_height_1058_bb82", |system, objects, given| {
        win_set_drag_height_1058_bb82(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_icon_1038_e196", |system, objects, given| {
        win_set_icon_1038_e196(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_icon_1048_e191", |system, objects, given| {
        win_set_icon_1048_e191(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("Screen_RButtonPressed", |system, objects, given| {
        screen_rbutton_pressed(
            system,
            &objects.screen,
            given.numbers[0] as i8,
            given.numbers[1],
            given.numbers[2],
        );
        nothing()
    }),
    ("is_ctrl_held", |system, _, _| number(is_ctrl_held(system))),
    ("list_hide_items", |system, objects, _| {
        list_hide_items(system, &objects.list);
        nothing()
    }),
    ("pump_messages_syskey", |system, _, _| {
        number(pump_messages_syskey(system))
    }),
    ("shift_key", |system, _, _| number(shift_key(system))),
    ("Screen_LButtonDownNow", |system, _, _| {
        number(screen_lbutton_down_now(system))
    }),
    ("mouse_right_down_1060_a830", |system, _, _| {
        number(mouse_right_down_1060_a830(system))
    }),
    ("MSIsWindowMaximized_of", |system, objects, _| {
        number(msis_window_maximized_of(system, &objects.screen))
    }),
    ("MSMaximizeWindow_of", |system, objects, _| {
        msmaximize_window_of(system, &objects.screen);
        nothing()
    }),
    ("MSRestoreWindow_of", |system, objects, _| {
        msrestore_window_of(system, &objects.screen);
        nothing()
    }),
    ("win_move_to_rect", |system, objects, given| {
        win_move_to_rect(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("MSGetSizeParent_of", |system, objects, _| {
        area(msget_size_parent_of(system, &objects.screen))
    }),
    ("MSGetWinSize_of_1048_e1d6", |system, objects, _| {
        area(msget_win_size_of_1048_e1d6(system, &objects.screen))
    }),
    ("MSSetCursor_of", |system, objects, given| {
        msset_cursor_of(system, &objects.screen, given.numbers[0], given.numbers[1]);
        nothing()
    }),
    ("win_load_cursor", |system, objects, given| {
        win_load_cursor(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("MSModifyMenu_1048_e300", |system, objects, given| {
        msmodify_menu_1048_e300(system, &objects.menu, given.long_number as i32, given.title);
        nothing()
    }),
    ("MSSetSBRange", |system, objects, given| {
        msset_sbrange(system, &objects.control, given.numbers[0], given.numbers[1]);
        nothing()
    }),
    ("copy_rect_to_screen", |system, objects, given| {
        copy_rect_to_screen(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("copy_rect_to_screen_1008_e5b8", |system, objects, given| {
        copy_rect_to_screen_1008_e5b8(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("copy_rect_to_screen_1010_2f5a", |system, objects, given| {
        copy_rect_to_screen_1010_2f5a(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("copy_rect_to_screen_1010_e6a4", |system, objects, given| {
        copy_rect_to_screen_1010_e6a4(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("copy_rect_to_screen_1020_ae42", |system, objects, given| {
        copy_rect_to_screen_1020_ae42(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("copy_rect_to_screen_1030_e699", |system, objects, given| {
        copy_rect_to_screen_1030_e699(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("copy_rect_to_screen_1038_888e", |system, objects, given| {
        copy_rect_to_screen_1038_888e(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("copy_rect_to_screen_1038_e38f", |system, objects, given| {
        copy_rect_to_screen_1038_e38f(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("copy_rect_to_screen_1040_af03", |system, objects, given| {
        copy_rect_to_screen_1040_af03(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("copy_rect_to_screen_1050_8bfa", |system, objects, given| {
        copy_rect_to_screen_1050_8bfa(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("DrawKingo", |system, objects, given| {
        draw_kingo(system, &objects.port, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("copy_rect_to_screen_1058_c340", |system, objects, given| {
        copy_rect_to_screen_1058_c340(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("copy_rect_to_screen_1060_631c", |system, objects, given| {
        copy_rect_to_screen_1060_631c(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("copy_rect_to_screen_1060_afe6", |system, objects, given| {
        copy_rect_to_screen_1060_afe6(system, &objects.port, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("copy_all_to_screen_1008_db30", |system, objects, _| {
        copy_all_to_screen_1008_db30(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("copy_all_to_screen_1010_2c4d", |system, objects, _| {
        copy_all_to_screen_1010_2c4d(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("copy_all_to_screen_1010_e3e6", |system, objects, _| {
        copy_all_to_screen_1010_e3e6(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("copy_all_to_screen_1020_abf0", |system, objects, _| {
        copy_all_to_screen_1020_abf0(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("copy_all_to_screen_1030_e504", |system, objects, _| {
        copy_all_to_screen_1030_e504(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("copy_all_to_screen_1038_8819", |system, objects, _| {
        copy_all_to_screen_1038_8819(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("copy_all_to_screen_1038_e428", |system, objects, _| {
        copy_all_to_screen_1038_e428(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("copy_all_to_screen_1040_abe0", |system, objects, _| {
        copy_all_to_screen_1040_abe0(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("copy_all_to_screen_1048_dd24", |system, objects, _| {
        copy_all_to_screen_1048_dd24(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("copy_all_to_screen_1050_843b", |system, objects, _| {
        copy_all_to_screen_1050_843b(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("copy_all_to_screen_1058_c1bf", |system, objects, _| {
        copy_all_to_screen_1058_c1bf(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("copy_all_to_screen_1060_610c", |system, objects, _| {
        copy_all_to_screen_1060_610c(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("copy_all_to_screen_1060_ae72", |system, objects, _| {
        copy_all_to_screen_1060_ae72(system, &objects.port, &objects.screen);
        nothing()
    }),
    ("FreezeMenus", |system, objects, _| {
        freeze_menus(system, &objects.menu);
        nothing()
    }),
    ("Popup_edit_y_size", |system, objects, _| {
        number(popup_edit_y_size(system, &objects.font))
    }),
    ("Popup_button_y_size", |system, objects, given| {
        let popup = Popup {
            vertical_padding: given.numbers[0],
            ..Popup::default()
        };
        number(popup_button_y_size(system, &popup, &objects.font))
    }),
    ("Popup_button_x_size", |system, objects, given| {
        let popup = Popup {
            horizontal_gap: given.numbers[1],
            ..Popup::default()
        };
        number(popup_button_x_size(
            system,
            &popup,
            &objects.font,
            given.title,
        ))
    }),
    ("ctl_move", |system, objects, given| {
        ctl_move(system, &objects.control, given.numbers[0], given.numbers[1]);
        nothing()
    }),
    ("MSSetSBValue", |system, objects, given| {
        let mut bar = ScrollBar::default();
        msset_sbvalue(system, &objects.control, &mut bar, given.numbers[0]);
        number(bar.place)
    }),
    ("win_set_client_size_1060_aecf", |system, objects, given| {
        win_set_client_size_1060_aecf(system, &objects.screen, given.numbers[0], given.numbers[1]);
        nothing()
    }),
    ("win_set_cursor_1038_e30a", |system, objects, given| {
        let cursor = Cursor {
            handle: given.numbers[0],
            ..Cursor::default()
        };
        win_set_cursor_1038_e30a(system, &objects.screen, &cursor);
        nothing()
    }),
    ("win_client_height_1048_e5aa", |system, objects, _| {
        number(win_client_height_1048_e5aa(system, &objects.screen))
    }),
    ("win_client_width_1048_e585", |system, objects, _| {
        number(win_client_width_1048_e585(system, &objects.screen))
    }),
    ("win_minimize_of", |system, objects, _| {
        win_minimize_of(system, &objects.screen);
        nothing()
    }),
    ("win_move_to_1048_d7e4", |system, objects, given| {
        win_move_to_1048_d7e4(system, &objects.screen, given.numbers[0], given.numbers[1]);
        nothing()
    }),
    ("port_set_capture", |system, objects, _| {
        port_set_capture(system, &objects.screen);
        nothing()
    }),
    ("port_release_capture", |system, objects, _| {
        port_release_capture(system, &objects.screen);
        nothing()
    }),
    ("win_redraw_menu_bar", |system, objects, given| {
        let window = EventWindow {
            menu: FarPointer(given.long_number),
            ..EventWindow::default()
        };
        win_redraw_menu_bar(system, &objects.screen, &window);
        nothing()
    }),
    ("win_redraw_menu_bar_1008_d7b3", |system, objects, given| {
        let window = EventWindow {
            menu: FarPointer(given.long_number),
            ..EventWindow::default()
        };
        win_redraw_menu_bar_1008_d7b3(system, &objects.screen, &window);
        nothing()
    }),
    ("menu_init", |system, objects, given| {
        menu_init(system, &mut objects.menu, given.numbers[0]);
        number(objects.menu.handle)
    }),
    ("cursor_load", |system, _, given| {
        let mut cursor = Cursor::default();
        cursor_load(system, &mut cursor, given.numbers[0]);
        pair((cursor.handle, cursor.id))
    }),
    ("menu_insert_1048_e260", |system, objects, given| {
        menu_insert_1048_e260(
            system,
            &objects.menu,
            given.numbers[0],
            given.numbers[1],
            given.title,
            given.long_number as u16,
        );
        nothing()
    }),
    ("menu_insert_auto", |system, objects, given| {
        menu_insert_auto(
            system,
            &objects.menu,
            given.numbers[0],
            given.numbers[1],
            given.title,
        );
        nothing()
    }),
    ("track_popup_submenu", |system, objects, given| {
        track_popup_submenu(
            system,
            &objects.screen,
            &objects.menu,
            given.numbers[0],
            given.numbers[1],
        );
        nothing()
    }),
    ("track_popup_submenu_1038_e2b5", |system, objects, given| {
        track_popup_submenu_1038_e2b5(
            system,
            &objects.screen,
            &objects.menu,
            given.numbers[0],
            given.numbers[1],
            given.numbers[2],
        );
        nothing()
    }),
    ("win_set_cursor_1060_6275", |system, objects, given| {
        let cursor = Cursor {
            handle: given.numbers[0],
            ..Cursor::default()
        };
        win_set_cursor_1060_6275(system, &objects.screen, &cursor, given.numbers[1]);
        nothing()
    }),
    ("win_select_palette_1060_b07f", |system, objects, given| {
        let colors = colors_of_palette(given.numbers[0] as u16);
        win_select_palette_1060_b07f(system, &objects.screen, &colors);
        nothing()
    }),
    ("MSSetEBLimit", |system, objects, given| {
        msset_eblimit(system, &objects.control, given.numbers[0]);
        nothing()
    }),
    ("ctl_get_scroll_range", |system, objects, _| {
        pair(ctl_get_scroll_range(system, &objects.control))
    }),
    ("eventwin_set_menu", |system, objects, _| {
        let mut window = EventWindow::default();
        eventwin_set_menu(
            system,
            &objects.screen,
            &mut window,
            FarPointer(MENU_OBJECT_MARK),
            &objects.menu,
        );
        number(window.menu.0 as i32)
    }),
];

#[test]
fn each_call_on_the_window_system_matches_the_original() {
    for (routine, thunk) in THUNKS {
        assert_thunk_matches(routine, thunk);
    }
}

#[test]
#[should_panic(expected = "list_hide_items reads item 4 of 4")]
fn a_list_that_counts_more_windows_than_it_has_is_refused() {
    let list = ListWindow {
        count: 5,
        item_windows: vec![0; 4],
    };
    let mut system = NotingSystem {
        calls: Vec::new(),
        answer: 0,
        letter_width: 0,
        desktop: DESKTOPS[0],
        pair: (0, 0),
        music_time: None,
        maximized: None,
        window_size: None,
        memory_locks: 0,
        files: NotedFileCalls::default(),
        cd_closings: 0,
        memory_unlocks: 0,
        picture_widths: None,
        picture_heights: None,
        made_ports_get_rows: false,
        marks_cut_pictures: false,
        disc: DiscPlayer::default(),
        mouse_looks: None,
        clicked_button: 0,
        focus_object: None,
    };
    list_hide_items(&mut system, &list);
}

/// Left out: line heights past 6553 either way, whose fifths do not fit 16 bits; the
/// oracle's 32-bit product would then be quartered differently from the original's.
#[test]
fn popup_item_y_size_matches_the_original() {
    /// Heights whose line and a quarter is below, at and above an item's width, heights
    /// above that width, the largest kept, and two below nought.
    const LINE_HEIGHTS: [u32; 12] = [0, 1, 12, 25, 26, 27, 32, 33, 100, 6553, 0xffff, 0xe667];
    let thunk: Thunk =
        |system, objects, _| number(popup_item_y_size(system, &Popup::default(), &objects.font));
    assert_thunk_matches_answering("Popup_item_y_size", thunk, &LINE_HEIGHTS);
}

/// The cases of `popup_item_y_size`, with what the popup holds afterwards.
#[test]
fn popup_set_font_matches_the_original() {
    /// Matches `oracle/groups/window_system.c`.
    const ROW_HEIGHT_UNSET: i16 = 0x5a5a;
    const FONT_NOT_SET: i32 = -0x5a5b;
    const LINE_HEIGHTS: [u32; 12] = [0, 1, 12, 25, 26, 27, 32, 33, 100, 6553, 0xffff, 0xe667];
    let thunk: Thunk = |system, objects, _| {
        let mut popup = Popup {
            row_height: ROW_HEIGHT_UNSET,
            ..Popup::default()
        };
        popup_set_font(system, &mut popup, FarPointer::default(), objects.font);
        if popup.font == objects.font {
            number(popup.row_height)
        } else {
            number(FONT_NOT_SET)
        }
    };
    assert_thunk_matches_answering("Popup_set_font", thunk, &LINE_HEIGHTS);
}

/// Matches `oracle/groups/window_system.c`: what the game's modal window is noted as while
/// it is the window object.
const WINDOW_OBJECT_MARK: u32 = 0x5749_4e00;

/// The window object of a system case, as a window whose modal loop runs.
struct ModalObject {
    screen: Screen,
    events: EventWindow,
}

impl ModalWindow for ModalObject {
    fn screen(&self) -> &Screen {
        &self.screen
    }

    fn events(&mut self) -> &mut EventWindow {
        &mut self.events
    }
}

/// Each window, with loops ended after one task, two and five.
#[test]
fn event_win_modal_matches_the_original() {
    const TASKS_BEFORE_THE_END: [u32; 3] = [1, 2, 5];
    let thunk: Thunk = |system, objects, _| {
        let mut game = Game::blank();
        let mut window = ModalObject {
            screen: objects.screen,
            events: EventWindow::default(),
        };
        event_win_modal(
            &mut game,
            system,
            &mut window,
            WindowRef(WINDOW_OBJECT_MARK),
        );
        let has_modal_window = game.modal_window != WindowRef::NONE;
        pair((window.events.running, i16::from(has_modal_window)))
    };
    assert_thunk_matches_answering("EventWin_Modal", thunk, &TASKS_BEFORE_THE_END);
}

/// Matches `oracle/groups/window_system.c`: the window shown over the desktop's window.
const SHOWN_OVER_DESKTOP: u32 = 0x5348_4f00;

/// Matches `oracle/groups/window_system.c`: where the super window's drawing port draws.
const SUPER_WINDOW_SURFACE: u32 = 0x5355_5000;
const SUPER_WINDOW_BOUNDS: Rect = Rect {
    left: 0,
    top: 0,
    right: 640,
    bottom: 480,
};

/// Every chained window, with the wait ended after one task, two and five.
#[test]
fn super_win_execute_matches_the_original() {
    const TASKS_BEFORE_THE_END: [u8; 3] = [1, 2, 5];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (variant, chained) in every_chained_window().into_iter().enumerate() {
        let tasks = cycled(&TASKS_BEFORE_THE_END, variant);
        oracle_input.extend(&chained.case_bytes);
        oracle_input.push(tasks);

        let mut game = Game::blank();
        let mut system = quiet_system();
        system.answer = u32::from(tasks);
        let mut window = SuperWindowParts {
            window: GameWindowParts {
                port: Port {
                    window: WindowRef(SUPER_WINDOW_SURFACE),
                    bounds: SUPER_WINDOW_BOUNDS,
                    ..Port::default()
                },
                screen: chained.screen,
                table: EventTable::EMPTY,
                events: EventWindow::NOT_RUNNING,
                dialog: chained.dialog,
                game: GameWindow::default(),
            },
            backdrop_screen: Screen::default(),
            backdrop_table: EventTable::EMPTY,
            backdrop_events: EventWindow::NOT_RUNNING,
            saved_colors: [0; GAME_COLOR_BYTES],
        };
        super_win_execute(&mut game, &mut system, &chained.controls, &mut window);
        let mut answer = system_answer_of(&chained.screen, &system);
        answer[4..6].copy_from_slice(&window.window.events.running.to_le_bytes());
        answer[6..8].copy_from_slice(&i16::from(game.is_modal_done).to_le_bytes());
        ported_results.extend(answer);
    }
    assert_matches_original("SuperWin_Execute", &oracle_input, &ported_results);
}

/// Matches `oracle/groups/window_system.c`: every byte of the popup before it is cleared.
const POPUP_BEFORE_CLEARING: i16 = 0x5a5a;

/// A popup with every number the runner's bytes make and every pointer set.
fn popup_before_clearing() -> Popup {
    const PLACE: Option<usize> = Some(0x5a5a_5a5a);
    const NUMBER: i16 = POPUP_BEFORE_CLEARING;
    const ROUTINE: Handler = Handler(0x5a5a_5a5a);
    Popup {
        min_height: NUMBER,
        line_count: NUMBER,
        edit_count: NUMBER,
        item_count: NUMBER,
        extra_button_count: NUMBER,
        button_count: NUMBER,
        extra_button_chosen: NUMBER,
        list_box: Some(MadeControl::default()),
        check_boxes: Some(MadeControls::default()),
        radios: Some(MadeControl::default()),
        edit_boxes: Some(MadeControls::default()),
        button_controls: Some(MadeControls::default()),
        columns: NUMBER,
        flags: NUMBER,
        list_width: NUMBER,
        list_height: NUMBER,
        list_rows: NUMBER,
        item_margin: NUMBER,
        vertical_padding: NUMBER,
        horizontal_padding: NUMBER,
        horizontal_gap: NUMBER,
        vertical_gap: NUMBER,
        text_color: NUMBER,
        alternate_color: NUMBER,
        highlight_color: NUMBER,
        result: NUMBER,
        label_width: NUMBER,
        item_width: NUMBER,
        width: NUMBER,
        text_left: NUMBER,
        text_top: NUMBER,
        edit_width: NUMBER,
        row_height: NUMBER,
        title: PLACE,
        chosen_item: PLACE,
        first_item: PLACE,
        last_item: PLACE,
        first_line: PLACE,
        first_edit: PLACE,
        first_picture: PLACE,
        chosen_picture: PLACE,
        current_picture: PLACE,
        picture_count: NUMBER,
        picture_width: NUMBER,
        on_click: ROUTINE,
        draw_sprite: ROUTINE,
        window: PopupWindow {
            screen: Screen {
                window: WindowRef(0x5a5a_5a5a),
                ..Screen::default()
            },
            ..PopupWindow::default()
        },
        window_width: NUMBER,
        window_left: NUMBER,
        window_top: NUMBER,
        window_height: NUMBER,
        position_left: NUMBER,
        position_top: NUMBER,
        requested_left: NUMBER,
        requested_top: NUMBER,
        origin_left: NUMBER,
        origin_top: NUMBER,
        box_left: NUMBER,
        box_top: NUMBER,
        box_width: NUMBER,
        box_height: NUMBER,
        framed: NUMBER,
        regions: Some(MadeControls::default()),
        ..Popup::default()
    }
}

/// What the oracle's runner writes of a cleared popup: every field `popup_clear` sets, then
/// the fields it leaves.
fn cleared_popup_bytes(popup: &Popup, font: Font) -> Vec<u8> {
    let is_set = |set: bool| i16::from(set);
    let numbers = [
        is_set(popup.window != PopupWindow::default()),
        popup.framed,
        is_set(popup.font == font),
        popup.line_count,
        popup.edit_count,
        popup.item_count,
        popup.picture_count,
        popup.button_count,
        popup.extra_button_count,
        popup.flags,
        popup.position_left,
        popup.position_top,
        popup.origin_left,
        popup.origin_top,
        popup.box_width,
        popup.box_height,
        popup.window_left,
        popup.window_top,
        popup.window_width,
        popup.window_height,
        popup.box_left,
        popup.box_top,
        popup.requested_left,
        popup.requested_top,
        popup.min_height,
        popup.label_width,
        popup.text_color,
        popup.highlight_color,
        popup.alternate_color,
        popup.item_width,
        popup.width,
        popup.picture_width,
        popup.edit_width,
        is_set(popup.chosen_item.is_some()),
        is_set(popup.chosen_picture.is_some()),
        is_set(popup.first_item.is_some()),
        is_set(popup.last_item.is_some()),
        is_set(popup.first_line.is_some()),
        is_set(popup.first_picture.is_some()),
        is_set(popup.first_edit.is_some()),
        popup.vertical_padding,
        popup.horizontal_padding,
        popup.vertical_gap,
        popup.horizontal_gap,
        popup.item_margin,
        popup.columns,
        is_set(popup.title.is_some()),
        is_set(popup.radios.is_some()),
        is_set(popup.edit_boxes.is_some()),
        is_set(popup.regions.is_some()),
        is_set(popup.check_boxes.is_some()),
        is_set(popup.button_controls.is_some()),
        is_set(popup.list_box.is_some()),
        is_set(popup.draw_sprite != Handler::NONE),
        is_set(popup.on_click != Handler::NONE),
        popup.result,
        popup.extra_button_chosen,
        is_set(popup.current_picture.is_some()),
        popup.list_width,
        popup.list_height,
        popup.list_rows,
        popup.text_left,
        popup.text_top,
        popup.row_height,
    ];
    numbers.into_iter().flat_map(i16::to_le_bytes).collect()
}

/// Fonts of two handles and heights; line heights that size the rows of a list below, at
/// and above an item's width, and past 16 bits; colours of nought, below and above 0x80,
/// and 0xff, each in each of the four places.
///
/// Left out, as the runner says: the pointers the port does not hold yet and the fields no
/// routine reads.
#[test]
fn popup_clear_matches_the_original() {
    const FONTS: [Font; 2] = [
        Font {
            handle: 0x123,
            height: 14,
        },
        Font {
            handle: -1,
            height: 0,
        },
    ];
    const LINE_HEIGHTS: [u32; 5] = [0, 12, 26, 33, 0xffff];
    const COLOURS: [[u8; 4]; 4] = [
        [0, 0, 0, 0],
        [0x4b, 0x80, 0xff, 7],
        [0xff, 1, 0x7f, 0x80],
        [0x80, 0xff, 0, 0x4b],
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for font in FONTS {
        for line_height in LINE_HEIGHTS {
            for colours in COLOURS {
                oracle_input.extend(font.handle.to_le_bytes());
                oracle_input.extend(font.height.to_le_bytes());
                oracle_input.extend(line_height.to_le_bytes());
                oracle_input.extend(colours);

                let [text, highlight, third, fourth] = colours;
                let look = ControlLook {
                    popup_text_color: text,
                    popup_hilite_color: highlight,
                    popup_third_setting: third,
                    popup_fourth_setting: fourth,
                    ..ControlLook::UNSET
                };
                let mut system = noting_system(line_height);
                let mut popup = popup_before_clearing();
                popup_clear(&mut system, &mut popup, font, &look);
                ported_results.extend(cleared_popup_bytes(&popup, font));
                ported_results.push(system.calls.len() as u8);
            }
        }
    }
    assert_matches_original("Popup_clear", &oracle_input, &ported_results);
}

/// What the oracle's runner writes of a popup's block: its kind, whether it owns its block,
/// has one and is locked, then what is handed out, its size and what is left.
fn popup_arena_bytes(arena: &Heap) -> Vec<u8> {
    let mut bytes = vec![
        arena.kind,
        u8::from(arena.owns_memory),
        u8::from(arena.memory.is_some()),
        u8::from(arena.is_locked),
    ];
    for count in [arena.used, arena.size, arena.avail] {
        bytes.extend(count.to_le_bytes());
    }
    bytes
}

fn picture_area_bytes(picture: &Sprite) -> Vec<u8> {
    let mut bytes = area_bytes(&picture.bounds);
    bytes.extend(area_bytes(&picture.area));
    bytes
}

/// Blocks of no size, one byte, the sizes the game asks for and the most 16 bits hold;
/// each with fonts of two handles and heights, line heights below and past an item's
/// width, and two sets of colours.
///
/// Left out, as the runner says: what the original's pictures hold that the port's do not.
#[test]
fn popup_ctor_matches_the_original() {
    const SIZES: [u16; 5] = [0, 1, 0x100, 0x800, 0xffff];
    const FONTS: [Font; 2] = [
        Font {
            handle: 0x123,
            height: 14,
        },
        Font {
            handle: -1,
            height: 0,
        },
    ];
    const LINE_HEIGHTS: [u32; 2] = [12, 33];
    const COLOURS: [[u8; 4]; 2] = [[0x4b, 0x80, 0xff, 7], [0xff, 1, 0x7f, 0x80]];
    let filled_picture = {
        let word = POPUP_BEFORE_CLEARING;
        let area = Rect {
            left: word,
            top: word,
            right: word,
            bottom: word,
        };
        Sprite {
            bounds: area,
            area,
            ..Sprite::EMPTY
        }
    };

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for size in SIZES {
        for font in FONTS {
            for line_height in LINE_HEIGHTS {
                for colours in COLOURS {
                    oracle_input.extend(size.to_le_bytes());
                    oracle_input.extend(font.handle.to_le_bytes());
                    oracle_input.extend(font.height.to_le_bytes());
                    oracle_input.extend(line_height.to_le_bytes());
                    oracle_input.extend(colours);

                    let [text, highlight, third, fourth] = colours;
                    let look = ControlLook {
                        popup_text_color: text,
                        popup_hilite_color: highlight,
                        popup_third_setting: third,
                        popup_fourth_setting: fourth,
                        ..ControlLook::UNSET
                    };
                    let mut system = noting_system(line_height);
                    let mut popup = Popup {
                        saved: filled_port(POPUP_BEFORE_CLEARING as u8),
                        portrait: filled_picture,
                        tile: filled_picture,
                        ..popup_before_clearing()
                    };
                    popup_ctor(&mut system, &mut popup, size, font, &look);
                    ported_results.extend(cleared_popup_bytes(&popup, font));
                    ported_results.extend(popup_arena_bytes(&popup.arena));
                    ported_results.extend(port_bytes(&popup.saved));
                    ported_results.extend(picture_area_bytes(&popup.portrait));
                    ported_results.extend(picture_area_bytes(&popup.tile));
                    extend_with_calls(&mut ported_results, &system);
                }
            }
        }
    }
    assert_matches_original("Popup_ctor", &oracle_input, &ported_results);
}

/// Matches `oracle/groups/window_system.c`: each table of the map's pictures numbered from
/// its own base, the sites around a square in a map three columns wide, and where a
/// square's overlays start in the seam block.
const FIRST_TERRAIN_PICTURE: i16 = 0x1000;
const FIRST_EDGE_PICTURE: i16 = 0x2000;
const FIRST_GROUND_PICTURE: i16 = 0x3000;
const FIRST_OVERLAY_PICTURE: i16 = 0x4000;
const SITE_PLANE_COLUMNS: i16 = 3;
const SITE_PLANE_BYTES: usize = 9;
const SQUARE_SEAMS_START: usize = 2;
const SEAM_BYTES: usize = 8;

fn number_pictures(pictures: &mut [Sprite], first_number: i16) {
    for (number, picture) in pictures.iter_mut().enumerate() {
        *picture = Sprite::EMPTY;
        picture.bounds.left = first_number + number as i16;
    }
}

/// The map's pictures numbered, and the square being drawn placed by the case's numbers
/// after the first, on the case's surface.
fn set_up_drawn_map_square(case: &DrawnCase, game: &mut Game) {
    let mut art = MapArt::EMPTY;
    number_pictures(&mut art.terrain, FIRST_TERRAIN_PICTURE);
    number_pictures(&mut art.edges, FIRST_EDGE_PICTURE);
    number_pictures(&mut art.bases, FIRST_GROUND_PICTURE);
    number_pictures(&mut art.overlays, FIRST_OVERLAY_PICTURE);
    game.map_art = art;
    let [_, shift_across, shift_down, square_across, square_down, _] = case.numbers;
    game.map_drawing = MapDrawing {
        port: Port {
            window: WindowRef(case.surface),
            ..Port::default()
        },
        picture_shift_across: shift_across as u8,
        picture_shift_down: shift_down as u8,
        square_across,
        square_down,
        overlay_position: SQUARE_SEAMS_START,
        ..MapDrawing::default()
    };
}

/// Shifts of nought and of a byte's most, places of nought, inside and below nought.
const MAP_SQUARE_PLACES: [[i16; 4]; 4] = [
    [0, 0, 0, 0],
    [16, 8, 64, 32],
    [255, 255, 600, 440],
    [3, 200, -40, -100],
];

fn map_square_cases(pictures: &[i16], more: &[[i16; 10]]) -> Vec<DrawnCase> {
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for picture in pictures {
            for [shift_across, shift_down, across, down] in MAP_SQUARE_PLACES {
                for more in more {
                    cases.push(DrawnCase {
                        numbers: [*picture, shift_across, shift_down, across, down, 0],
                        more: *more,
                        ..window
                    });
                }
            }
        }
    }
    cases
}

/// The first, a middle and the last terrain picture, at each place.
#[test]
fn generate_terrain_sprite_matches_the_original() {
    let cases = map_square_cases(&[0, 0x51, 0xbd], &[[0; 10]]);
    assert_drawn_as_the_original("GenerateTerrainSprite", &cases, |case, game, system| {
        set_up_drawn_map_square(case, game);
        let [kind, across, down, ..] = case.numbers;
        generate_terrain_sprite(game, system, &case.port(), kind as u8, across, down);
        NO_NUMBERS
    });
}

#[test]
fn draw_terrain_sprite_matches_the_original() {
    let cases = map_square_cases(&[0, 0x51, 0xbd], &[[0; 10]]);
    assert_drawn_as_the_original("draw_terrain_sprite", &cases, |case, game, system| {
        set_up_drawn_map_square(case, game);
        draw_terrain_sprite(game, system, case.numbers[0] as u8);
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "draw_terrain_sprite draws terrain picture 190 of 190")]
fn a_terrain_picture_past_the_last_is_refused() {
    let case = DrawnCase::PLAIN;
    draw_terrain_sprite(&case.game(), &mut case.system(), 0xbe);
}

/// Every combination of seen and unseen sides, under a seen bit, under another bit, and
/// when everything is shown.
#[test]
fn draw_neighbor_sprite_matches_the_original() {
    let side_sites: Vec<[i16; 10]> = (0..16)
        .map(|seen_sides: i16| {
            let mut more = [0; 10];
            for (side, site) in more.iter_mut().take(4).enumerate() {
                *site = if seen_sides & (1 << side) != 0 {
                    0x30
                } else {
                    0x0f
                };
            }
            more
        })
        .collect();
    let cases = map_square_cases(&[0, 0x10, 0x20], &side_sites);
    assert_drawn_as_the_original("draw_neighbor_sprite", &cases, |case, game, system| {
        set_up_drawn_map_square(case, game);
        let mut sites = vec![0; SITE_PLANE_BYTES];
        let square = SITE_PLANE_BYTES / 2;
        let columns = SITE_PLANE_COLUMNS as usize;
        sites[square - columns] = case.more[0] as u8;
        sites[square + columns] = case.more[1] as u8;
        sites[square - 1] = case.more[2] as u8;
        sites[square + 1] = case.more[3] as u8;
        game.map_size.width = SITE_PLANE_COLUMNS;
        game.map.sites = sites;
        game.drawn_squares.region_site_position = square;
        game.drawn_squares.region_seen_mask = case.numbers[0] as u8;
        draw_neighbor_sprite(game, system);
        NO_NUMBERS
    });
}

/// The first, a middle and the last ground; squares with no overlays, with all four, with
/// some, and with the first and the last overlay.
#[test]
fn draw_tile_with_overlays_matches_the_original() {
    let overlays = [
        [-1, -1, -1, -1],
        [0, 1, 2, 3],
        [-1, 7, -128, 0x2b],
        [0x2b, -1, 0, -2],
    ];
    let more: Vec<[i16; 10]> = overlays
        .iter()
        .map(|square| {
            let mut more = [0; 10];
            more[..OVERLAYS_PER_SQUARE].copy_from_slice(square);
            more
        })
        .collect();
    let cases = map_square_cases(&[0, 0x11, 0x1a], &more);
    assert_drawn_as_the_original("draw_tile_with_overlays", &cases, |case, game, system| {
        set_up_drawn_map_square(case, game);
        let mut seams = vec![0; SEAM_BYTES];
        for (overlay, number) in case.more.iter().take(OVERLAYS_PER_SQUARE).enumerate() {
            seams[SQUARE_SEAMS_START + overlay] = *number as u8;
        }
        game.seam_block = Some(seams);
        draw_tile_with_overlays(game, system, case.numbers[0] as u8);
        NO_NUMBERS
    });
}

/// Matches `oracle/groups/window_system.c`: the seam block the tiles are drawn from.
const TILE_SEAM_BYTES: usize = 64;
const TILE_SEAMS: [i8; 8] = [-1, 0, 0x2b, 5, -128, 17, -2, 30];

/// The first, a middle and the last ground; at places of nought, inside and below nought;
/// squares of each column and row of maps two and three columns wide, whose overlays are
/// none, some and all, the first and the last.
#[test]
fn generate_terrain_tile_matches_the_original() {
    const GROUNDS: [i16; 3] = [0, 0x11, 0x1a];
    const PLACES: [[i16; 2]; 3] = [[0, 0], [64, 32], [-5, -40]];
    const MAP_WIDTHS: [i16; 2] = [2, 3];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for ground in GROUNDS {
            for [x, y] in PLACES {
                for width in MAP_WIDTHS {
                    let rows = TILE_SEAM_BYTES as i16 / (OVERLAYS_PER_SQUARE as i16 * width);
                    for row in 0..rows {
                        for column in 0..width {
                            cases.push(DrawnCase {
                                numbers: [ground, x, y, column, row, width],
                                ..window
                            });
                        }
                    }
                }
            }
        }
    }
    assert_drawn_as_the_original("GenerateTerrainTile", &cases, |case, game, system| {
        set_up_drawn_map_square(case, game);
        let [ground, x, y, column, row, width] = case.numbers;
        let seams = (0..TILE_SEAM_BYTES)
            .map(|place| TILE_SEAMS[place % TILE_SEAMS.len()] as u8)
            .collect();
        game.seam_block = Some(seams);
        game.map_size.width = width;
        let port = case.port();
        generate_terrain_tile(game, system, &port, ground as u8, x, y, column, row);
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "GenerateTerrainTile reads bytes 64 to 67 of a seam block of 64")]
fn a_tile_past_the_seam_block_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    game.seam_block = Some(vec![0xff; TILE_SEAM_BYTES]);
    game.map_size.width = 2;
    generate_terrain_tile(&game, &mut case.system(), &case.port(), 0, 0, 0, 0, 8);
}

#[test]
#[should_panic(expected = "draw_tile_with_overlays draws overlay picture 44 of 44")]
fn an_overlay_past_the_last_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    let mut seams = vec![0xff; SEAM_BYTES];
    seams[SQUARE_SEAMS_START] = 0x2c;
    game.seam_block = Some(seams);
    game.map_drawing.overlay_position = SQUARE_SEAMS_START;
    draw_tile_with_overlays(&game, &mut case.system(), 0);
}

/// Matches `oracle/groups/window_system.c`.
const DRAWN_MAP_COLUMNS: i16 = 6;
const DRAWN_MAP_ROWS: i16 = 6;
const DRAWN_MAP_SQUARES: usize = (DRAWN_MAP_COLUMNS * DRAWN_MAP_ROWS) as usize;
const RESOURCE_KINDS: i16 = 14;
const COMPASS_COLUMN_STEPS: [i8; 9] = [0, 1, 1, 1, 0, -1, -1, -1, 0];
const COMPASS_ROW_STEPS: [i8; 9] = [-1, -1, 0, 1, 1, 1, 0, -1, 0];
const SIDE_COLUMN_STEPS: [i8; 5] = [0, 0, -1, 1, 0];
const SIDE_ROW_STEPS: [i8; 5] = [-1, 1, 0, 0, 0];

/// A square of a small map drawn, with the map's planes of terrain, features, continents and
/// sites.
struct MapSquareCase {
    drawn: DrawnCase,
    planes: [[u8; DRAWN_MAP_SQUARES]; 4],
}

impl DrawnCaseWithMore for MapSquareCase {
    fn drawn(&self) -> &DrawnCase {
        &self.drawn
    }

    fn more_input(&self) -> Vec<u8> {
        self.planes.concat()
    }
}

struct Dice(u32);

impl Dice {
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % sides
    }

    fn one_in(&mut self, sides: u32) -> bool {
        self.roll(sides) == 0
    }

    /// Water as many times in ten as asked; the kinds stop at sea lane, as the ground
    /// pictures do.
    fn terrain(&mut self, water_in_ten: u32) -> u8 {
        const OCEAN: u8 = 25;
        const SEA_LANE: u8 = 26;
        const HIGH_GROUND: u8 = 0x20;
        const RIVER: u8 = 0x40;
        const MOUNTAINS_OR_MAJOR_RIVER: u8 = 0x80;

        let kind = if self.roll(10) < water_in_ten {
            self.pick(&[OCEAN, SEA_LANE])
        } else {
            self.roll(25) as u8
        };
        let mut terrain = kind;
        for (flag, sides) in [(HIGH_GROUND, 4), (RIVER, 3), (MOUNTAINS_OR_MAJOR_RIVER, 2)] {
            if self.one_in(sides) {
                terrain |= flag;
            }
        }
        terrain
    }

    fn pick<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[self.roll(choices.len() as u32) as usize]
    }
}

/// Most maps are two fifths water, so that coasts of every shape are found; the rest are
/// open sea. Most have roads everywhere; the rest have few, so that a road can stand alone.
fn map_square_case(dice: &mut Dice, number: usize) -> MapSquareCase {
    const ROAD_OR_SETTLEMENT: u8 = 0x0a;

    let water_in_ten = dice.pick(&[4, 4, 9]);
    let has_few_roads = dice.one_in(3);
    let terrain = std::array::from_fn(|_| dice.terrain(water_in_ten));
    let features = std::array::from_fn(|_| {
        let feature = dice.roll(256) as u8;
        if has_few_roads && !dice.one_in(8) {
            feature & !ROAD_OR_SETTLEMENT
        } else {
            feature
        }
    });
    let continents = std::array::from_fn(|_| {
        let nation = dice.pick(&[0x0f, 0x0f, 0x00, 0x03, 0x0a]);
        (nation << 4) | dice.roll(16) as u8
    });
    let sites = std::array::from_fn(|_| dice.roll(256) as u8);
    let [shift_across, shift_down, across, down] = MAP_SQUARE_PLACES[number % 4];
    let window = drawn_windows()[number / 4 % 2];
    let is_on_border = i16::from(dice.one_in(10));
    let map_mode = dice.pick(&[0, 0, 0, 1, 2, 3]);
    let seen_mask = dice.pick(&[0, 0, 0x01, 0x10, 0x80]);
    let scenery_seed = dice.pick(&[0, 1, 0x1234, -7, i16::MAX]);
    let column = 1 + dice.roll(4) as i16;
    let row = 1 + dice.roll(4) as i16;
    let overlays: [i16; 4] = std::array::from_fn(|_| {
        if dice.one_in(3) {
            dice.roll(0x2c) as i16
        } else {
            -1
        }
    });
    let square_size = dice.pick(&[16, 15, 32, 600, -9]);
    let mut more = [0; 10];
    more[..4].copy_from_slice(&[seen_mask, scenery_seed, column, row]);
    more[4..8].copy_from_slice(&overlays);
    more[8] = square_size;
    more[9] = dice.pick(&[16, 15, 33, 600, -9]);
    MapSquareCase {
        drawn: DrawnCase {
            numbers: [
                is_on_border,
                shift_across,
                shift_down,
                across,
                down,
                map_mode,
            ],
            more,
            ..window
        },
        planes: [terrain, features, continents, sites],
    }
}

fn set_up_drawn_map(case: &MapSquareCase, game: &mut Game) {
    let drawn = &case.drawn;
    set_up_drawn_map_square(drawn, game);
    let [plane_of_terrain, features, continents, sites] = case.planes.map(|plane| plane.to_vec());
    game.map_size = MapSize {
        width: DRAWN_MAP_COLUMNS,
        height: DRAWN_MAP_ROWS,
    };
    game.map = MapPlanes {
        terrain: plane_of_terrain,
        features,
        continents,
        sites,
    };
    game.terrain_bonuses = std::array::from_fn(|terrain| terrain as i16 % RESOURCE_KINDS);
    game.steps = StepTables {
        column_steps: COMPASS_COLUMN_STEPS,
        row_steps: COMPASS_ROW_STEPS,
        side_column_steps: SIDE_COLUMN_STEPS,
        side_row_steps: SIDE_ROW_STEPS,
        ..StepTables::BLANK
    };
    game.map_mode = drawn.numbers[5];
    let [seen_mask, scenery_seed, column, row, ..] = drawn.more;
    game.scenery_seed = scenery_seed;
    let position = (row * DRAWN_MAP_COLUMNS + column) as usize;
    game.drawn_squares = DrawnSquares {
        region_terrain_position: position,
        region_feature_position: position,
        region_site_position: position,
        region_seen_mask: seen_mask as u8,
        ..DrawnSquares::default()
    };
    game.map_drawing.square_column = column;
    game.map_drawing.square_row = row;
    game.view.square_width = drawn.more[8];
    game.view.square_height = drawn.more[9];
    let mut seams = vec![0; SEAM_BYTES];
    for (overlay, number) in drawn.more[4..8].iter().enumerate() {
        seams[SQUARE_SEAMS_START + overlay] = *number as u8;
    }
    game.seam_block = Some(seams);
}

fn drawn_square_state(game: &Game) -> Vec<u8> {
    let squares = &game.drawn_squares;
    let around = &squares.region_surroundings;
    let mut state = vec![
        squares.region_feature,
        squares.region_site,
        around.terrain,
        around.terrain_class,
        around.land_neighbours,
        around.land_mask,
    ];
    state.extend(around.corner_bits);
    state.push(game.map_drawing.picture_shift_across);
    state.push(game.map_drawing.picture_shift_down);
    state
}

/// Squares of small maps of every kind of terrain, with and without high ground, rivers,
/// plowing, roads, settlements, resources and rumours, seen and unseen, in each map mode.
#[test]
fn map_draw_square_matches_the_original() {
    const CASES: usize = 1500;

    let mut dice = Dice(0x5eed);
    let cases: Vec<MapSquareCase> = (0..CASES)
        .map(|number| map_square_case(&mut dice, number))
        .collect();
    assert_drawn_with_more_as_the_original("map_draw_square", &cases, |case, game, system| {
        set_up_drawn_map(case, game);
        map_draw_square(game, system, case.drawn.numbers[0] != 0);
        (NO_NUMBERS, drawn_square_state(game))
    });
}

/// Matches `oracle/groups/window_system.c`.
const REGION_OVERLAY_KINDS: usize = 0x31;
const REGION_SEAM_BYTES: usize = DRAWN_MAP_SQUARES * 4;
const NO_OVERLAY: u8 = 0xff;
/// The first column or row of a region: mostly inside the map's border, sometimes on it or
/// before the map.
const REGION_STARTS: [i16; 10] = [-1, 0, 1, 1, 2, 2, 3, 3, 4, 5];

/// A region of one of the small maps drawn for a nation, of up to three squares each way
/// so that what it draws stays within the calls compared, at each zoom the game offers,
/// around the map's squares and past its edges. Left out: a frame wider or higher than
/// shows the whole map, as the oracle's view keeps within the map where the 1995 one did
/// not; and a region or a frame that would start the drawing past the map's last square,
/// where map_draw_square stops at the read past the map.
fn map_region_case(dice: &mut Dice, number: usize) -> MapSquareCase {
    let mut case = map_square_case(dice, number);
    let zoom = dice.pick(&[-4, -2, 0, 2]);
    let square_size = square_size_at(zoom);
    let map_mode = case.drawn.numbers[5];
    case.drawn.numbers = [
        dice.pick(&REGION_STARTS),
        dice.pick(&REGION_STARTS),
        dice.pick(&[0, 1, 2, 2, 3, 3, 3]),
        dice.pick(&[0, 1, 2, 2, 3, 3, 3]),
        dice.pick(&[-1, -5, 0, 1, 3, 4, 7, 8, 12]),
        map_mode,
    ];
    let more = &mut case.drawn.more;
    more[2] = dice.roll(8) as i16 - 1;
    more[3] = dice.roll(8) as i16 - 1;
    more[4] = frame_side(dice, square_size, DRAWN_MAP_COLUMNS - 1);
    more[5] = frame_side(dice, square_size, DRAWN_MAP_ROWS - 1);
    more[6] = zoom;
    more[7] = dice.pick(&[0, 3, 120, -20]);
    more[8] = dice.pick(&[0, 7, 90, -5]);
    case
}

/// The side of a square on the map at a zoom, in pixels.
fn square_size_at(zoom: i16) -> i16 {
    map_win_tile_size(&MapWindow {
        zoom,
        ..MapWindow::default()
    })
}

/// A side of the map window's frame of at least a pixel, half the time one that shows as
/// many squares as are asked for at most.
fn frame_side(dice: &mut Dice, square_size: i16, most_squares: i16) -> i16 {
    let widest = most_squares * square_size;
    if dice.one_in(2) {
        widest - dice.roll(square_size as u32) as i16
    } else {
        1 + dice.roll(widest as u32) as i16
    }
}

fn set_up_map_window_of_the_region(case: &DrawnCase, game: &mut Game) {
    let [_, _, center_column, center_row, frame_width, frame_height, zoom, frame_left, frame_top, _] =
        case.more;
    game.view.center_column = center_column;
    game.view.center_row = center_row;
    game.map_window = MapWindowObject {
        child: ChildWindow {
            rect: Rect {
                left: frame_left,
                top: frame_top,
                right: frame_left + frame_width,
                bottom: frame_top + frame_height,
            },
            ..ChildWindow::default()
        },
        map: MapWindow {
            zoom,
            ..MapWindow::default()
        },
        ..MapWindowObject::default()
    };
    game.seam_block = Some(region_seam_block());
}

/// Matches `oracle/groups/window_system.c`: each place holds its own number modulo the
/// kinds, or none where that is past the overlays.
fn region_seam_block() -> Vec<u8> {
    (0..REGION_SEAM_BYTES)
        .map(|place| {
            let overlay = place % REGION_OVERLAY_KINDS;
            if overlay < OVERLAY_SPRITE_COUNT {
                overlay as u8
            } else {
                NO_OVERLAY
            }
        })
        .collect()
}

fn tile_square_state(game: &Game) -> Vec<u8> {
    let squares = &game.drawn_squares;
    let around = &squares.tile_surroundings;
    let mut state = vec![
        around.terrain,
        around.terrain_class,
        around.land_neighbours,
        around.land_mask,
    ];
    state.extend(around.corner_bits);
    for position in [squares.tile_terrain_position, squares.tile_feature_position] {
        state.extend((position as i16).to_le_bytes());
    }
    state
}

/// Squares of small maps as for map_draw_square, each drawn onto the case's window at the
/// place the case gives, at each size of square.
#[test]
fn generate_terrain_matches_the_original() {
    const CASES: usize = 1500;

    let mut dice = Dice(0x6e7e);
    let cases: Vec<MapSquareCase> = (0..CASES)
        .map(|number| map_square_case(&mut dice, number))
        .collect();
    assert_drawn_with_more_as_the_original("GenerateTerrain", &cases, |case, game, system| {
        set_up_drawn_map(case, game);
        game.seam_block = Some(region_seam_block());
        let [_, _, _, across, down, _] = case.drawn.numbers;
        let [_, _, column, row, _, _, _, _, size, _] = case.drawn.more;
        generate_terrain(
            game,
            system,
            &case.drawn.port(),
            column,
            row,
            across,
            down,
            size,
        );
        (NO_NUMBERS, tile_square_state(game))
    });
}

fn drawn_region_state(game: &Game) -> Vec<u8> {
    let view = &game.view;
    let drawing = &game.map_drawing;
    let squares = &game.drawn_squares;
    let mut state: Vec<u8> = [
        view.columns,
        view.rows,
        view.first_column,
        view.first_row,
        view.last_column,
        view.last_row,
        view.square_width,
        view.square_height,
        drawing.square_column,
        drawing.square_row,
        drawing.square_across,
        drawing.square_down,
    ]
    .into_iter()
    .flat_map(i16::to_le_bytes)
    .collect();
    state.push(squares.region_seen_mask);
    for position in [
        squares.region_terrain_position,
        squares.region_feature_position,
        squares.region_site_position,
    ] {
        state.extend((position as i16).to_le_bytes());
    }
    state.extend(drawn_square_state(game));
    state
}

#[test]
fn generate_terrain_map_region_matches_the_original() {
    const CASES: usize = 2000;

    let mut dice = Dice(0x7e61);
    let cases: Vec<MapSquareCase> = (0..CASES)
        .map(|number| map_region_case(&mut dice, number))
        .collect();
    assert_drawn_with_more_as_the_original(
        "GenerateTerrainMapRegion",
        &cases,
        |case, game, system| {
            set_up_drawn_map(case, game);
            set_up_map_window_of_the_region(&case.drawn, game);
            let [x, y, width, height, nation, _] = case.drawn.numbers;
            generate_terrain_map_region(game, system, x, y, width, height, nation);
            (NO_NUMBERS, drawn_region_state(game))
        },
    );
}

/// Views of up to three squares each way, so that what they draw stays within the calls
/// compared, for each nation of the regions.
fn map_view_cases(seed: u32) -> Vec<MapSquareCase> {
    const CASES: usize = 1000;
    const MOST_SQUARES_SHOWN: i16 = 3;

    let mut dice = Dice(seed);
    (0..CASES)
        .map(|number| {
            let mut case = map_region_case(&mut dice, number);
            let more = &mut case.drawn.more;
            let square_size = square_size_at(more[6]);
            more[4] = frame_side(&mut dice, square_size, MOST_SQUARES_SHOWN);
            more[5] = frame_side(&mut dice, square_size, MOST_SQUARES_SHOWN);
            case
        })
        .collect()
}

/// The map window's whole view.
#[test]
fn generate_terrain_map_matches_the_original() {
    let cases = map_view_cases(0x3a9);
    assert_drawn_with_more_as_the_original("GenerateTerrainMap", &cases, |case, game, system| {
        set_up_drawn_map(case, game);
        set_up_map_window_of_the_region(&case.drawn, game);
        generate_terrain_map(game, system, case.drawn.numbers[4]);
        (NO_NUMBERS, drawn_region_state(game))
    });
}

#[test]
fn piece_init_matches_the_original() {
    let thunk: Thunk = |system, objects, given| {
        let mut game = Game::blank();
        game.flag_sprite.bounds.left = given.numbers[0];
        game.icon_port.window = objects.screen.window;
        piece_init(&mut game, system);
        nothing()
    };
    assert_thunk_matches("PieceInit", thunk);
}

/// The founding fathers' pictures loaded in turn, with the game's random numbers starting
/// from the system's answer and answered as they stand after. The first two states draw
/// nought, then nought again, before the colour table's seed.
#[test]
fn preload_pictures_matches_the_original() {
    const RANDOM_STATES: [u32; 5] = [0x56da_ebe3, 0xd6da_ebe3, 0, 0x0001_8001, 0xfffe_7fff];
    let thunk: Thunk = |system, _, _| {
        let mut game = Game::blank();
        game.random.state = system.answer;
        preload_pictures(&mut game, system);
        number(game.random.state as i32)
    };
    assert_thunk_matches_answering("preload_pictures", thunk, &RANDOM_STATES);
}

/// The map window's whole view, as for GenerateTerrainMap, drawn in the mode and from the
/// mode before that the first two numbers of each case give.
#[test]
fn redraw_map_in_mode_matches_the_original() {
    let cases = map_view_cases(0x4b7);
    assert_drawn_with_more_as_the_original("redraw_map_in_mode", &cases, |case, game, system| {
        set_up_drawn_map(case, game);
        set_up_map_window_of_the_region(&case.drawn, game);
        game.redraw_mode = case.drawn.numbers[1];
        redraw_map_in_mode(game, system, case.drawn.numbers[4], case.drawn.numbers[0]);
        let mut state = drawn_region_state(game);
        state.extend(game.redraw_mode.to_le_bytes());
        (NO_NUMBERS, state)
    });
}

/// The game's map window's whole view as bare terrain, for each nation of the regions and
/// with the whole map shown, as 1 and as another number that is not nought.
#[test]
fn map_win_reveal_hidden_terrain_matches_the_original() {
    let mut dice = Dice(0x1d5);
    let mut cases = map_view_cases(0x5e1);
    for case in &mut cases {
        case.drawn.numbers[0] = dice.pick(&[0, 0, 1, 0x100]);
    }
    assert_drawn_with_more_as_the_original(
        "MapWin_RevealHiddenTerrain",
        &cases,
        |case, game, system| {
            let drawn = &case.drawn;
            set_up_drawn_map(case, game);
            set_up_map_window_of_the_region(drawn, game);
            game.map_window.port = drawn.port();
            game.map_window.screen = drawn.screen();
            game.map_drawing.port = picture_port_of(drawn);
            let header = &mut game.header.0;
            header[HEADER_REVEAL_ALL_OFFSET..][..2]
                .copy_from_slice(&drawn.numbers[0].to_le_bytes());
            header[HEADER_VIEW_NATION_OFFSET..][..2]
                .copy_from_slice(&drawn.numbers[4].to_le_bytes());
            map_win_reveal_hidden_terrain(game, system);
            let mut state = drawn_region_state(game);
            state.extend(game.map_mode.to_le_bytes());
            (NO_NUMBERS, state)
        },
    );
}

/// Matches `oracle/groups/window_system.c`.
const MONSTER_EVENTS: usize = 8;

/// The opening's creatures: events, slots and the step of the scroll.
struct MonsterCase {
    drawn: DrawnCase,
    events: [MonsterEvent; MONSTER_EVENTS],
    slots: [MonsterSlot; MONSTER_SLOT_COUNT],
}

impl DrawnCaseWithMore for MonsterCase {
    fn drawn(&self) -> &DrawnCase {
        &self.drawn
    }

    fn more_input(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for event in self.events {
            for number in [event.time, event.count, event.kind] {
                bytes.extend(number.to_le_bytes());
            }
        }
        bytes.extend(self.slots.iter().flat_map(slot_bytes));
        bytes
    }
}

fn slot_bytes(slot: &MonsterSlot) -> Vec<u8> {
    let mut bytes = vec![slot.active as u8, 0];
    bytes.extend(slot.frame.to_le_bytes());
    bytes.extend(slot.count.to_le_bytes());
    bytes
}

const MONSTER_FRAME_COUNTS: [usize; MONSTER_SLOT_COUNT] = [
    MONSTER1_FRAMES,
    MONSTER2_FRAMES,
    MONSTER3_FRAMES,
    MONSTER4_FRAMES,
    1,
    MONSTER5_FRAMES,
    MONSTER6_FRAMES,
];

/// Steps of the scroll on each side of where the timed creature changes, and the ends of
/// 16 bits.
const SCROLL_STEPS: [i16; 18] = [
    0,
    0x10d,
    0x10e,
    0x131,
    0x132,
    0x159,
    0x15a,
    0x185,
    0x186,
    0x1b7,
    0x1b8,
    0x1d7,
    0x1d8,
    0x1f7,
    0x1f8,
    i16::MAX,
    -1,
    i16::MIN,
];

/// Events of every kind, some due now and some not, ended at any place but the first; and
/// slots shown, not shown and marked otherwise, at any frame they have, with counts that
/// run out and wrap. The frame of a slot that is shown is one its pictures have.
fn monster_case(dice: &mut Dice, number: usize) -> MonsterCase {
    let scroll = SCROLL_STEPS[number % SCROLL_STEPS.len()];
    let ending = 1 + dice.roll(MONSTER_EVENTS as u32 - 1) as usize;
    let events = std::array::from_fn(|index| {
        let time = dice.pick(&[scroll, scroll, scroll.wrapping_add(1), END_OF_EVENTS]);
        MonsterEvent {
            time: if index == ending { END_OF_EVENTS } else { time },
            count: dice.pick(&[0, 1, 3, -2, i16::MAX]),
            kind: dice.roll(10) as i16,
        }
    });
    let slots = std::array::from_fn(|slot| {
        let active = dice.pick(&[0, 0, 1, 1, 2, -1]);
        let frames = MONSTER_FRAME_COUNTS[slot] as u32;
        MonsterSlot {
            active,
            frame: if active == 1 {
                dice.roll(frames) as i16
            } else {
                dice.pick(&[0, 3, -4, 99])
            },
            count: dice.pick(&[0, 1, 5, -1, i16::MIN]),
        }
    });
    MonsterCase {
        drawn: DrawnCase {
            numbers: [scroll, 0, 0, 0, 0, 0],
            ..drawn_windows()[number / SCROLL_STEPS.len() % 2]
        },
        events,
        slots,
    }
}

fn blank_opening() -> Opening {
    Opening {
        window: Port::default(),
        scene: Port::default(),
        screen: Screen::default(),
        behind_ship: Port::default(),
        behind_ship_area: Rect::default(),
        ship_area: Rect::default(),
        credit_cues: Vec::new(),
        credit_banners: [Sprite::EMPTY; CREDIT_BANNER_COUNT],
        credit_index: 0,
        credit_shown: 0,
        ship_path: Vec::new(),
        frame: 0,
        ship_stopped_at: Point::default(),
        title_deadline: 0,
        logo: Sprite::EMPTY,
        sailing_frames: [Sprite::EMPTY; SAILING_FRAMES],
        stopping_frames: [Sprite::EMPTY; STOPPING_FRAMES],
        anchored_frames: [Sprite::EMPTY; ANCHORED_FRAMES],
        monster_events: Vec::new(),
        scroll: 0,
        monster_slots: [MonsterSlot::default(); MONSTER_SLOT_COUNT],
        timed_monster: [Sprite::EMPTY; TIMED_MONSTER_FRAMES],
        monster1: [Sprite::EMPTY; MONSTER1_FRAMES],
        monster2: [Sprite::EMPTY; MONSTER2_FRAMES],
        monster3: [Sprite::EMPTY; MONSTER3_FRAMES],
        monster4: [Sprite::EMPTY; MONSTER4_FRAMES],
        monster5: [Sprite::EMPTY; MONSTER5_FRAMES],
        monster6: [Sprite::EMPTY; MONSTER6_FRAMES],
        state: 0,
        skip: 0,
        sequence_done: 0,
        ship_sprite: None,
        ship_x: 0,
        ship_y: 0,
        sound_played: false,
    }
}

fn opening_of(case: &MonsterCase) -> Opening {
    let mut opening = Opening {
        scene: Port {
            window: WindowRef(case.drawn.surface),
            ..Port::default()
        },
        monster_events: case.events.to_vec(),
        scroll: case.drawn.numbers[0],
        monster_slots: case.slots,
        ..blank_opening()
    };
    number_monster_pictures(&mut opening);
    opening
}

/// Each table of the creatures' pictures numbered from its own base.
fn number_monster_pictures(opening: &mut Opening) {
    number_pictures(&mut opening.timed_monster, 0x100);
    number_pictures(&mut opening.monster1, 0x200);
    number_pictures(&mut opening.monster2, 0x300);
    number_pictures(&mut opening.monster3, 0x400);
    number_pictures(&mut opening.monster4, 0x500);
    number_pictures(&mut opening.monster5, 0x600);
    number_pictures(&mut opening.monster6, 0x700);
}

fn assert_monsters_drawn_as_the_original(routine: &str, draw: fn(&mut Opening, &mut NotingSystem)) {
    const CASES: usize = 1200;

    let mut dice = Dice(routine.len() as u32);
    let cases: Vec<MonsterCase> = (0..CASES)
        .map(|number| monster_case(&mut dice, number))
        .collect();
    assert_drawn_with_more_as_the_original(routine, &cases, |case, _game, system| {
        let mut opening = opening_of(case);
        draw(&mut opening, system);
        let slots = opening.monster_slots.iter().flat_map(slot_bytes).collect();
        (NO_NUMBERS, slots)
    });
}

#[test]
fn opening_do_monsters_matches_the_original() {
    assert_monsters_drawn_as_the_original("Opening_DoMonsters", |opening, system| {
        opening_do_monsters(opening, system)
    });
}

#[test]
fn opening_un_do_monsters_matches_the_original() {
    assert_monsters_drawn_as_the_original("Opening_UnDoMonsters", |opening, system| {
        opening_un_do_monsters(opening, system)
    });
}

#[test]
#[should_panic(expected = "Opening_DoMonsters reads event 2 of a list of 2")]
fn monster_events_without_an_end_are_refused() {
    let mut opening = opening_of(&monster_case(&mut Dice(1), 0));
    opening.monster_events = vec![MonsterEvent::default(); 2];
    opening_do_monsters(&mut opening, &mut DrawnCase::PLAIN.system());
}

#[test]
#[should_panic(expected = "Opening_DoMonsters draws frame 13 of 13")]
fn a_monster_frame_past_its_pictures_is_refused() {
    let mut opening = opening_of(&monster_case(&mut Dice(1), 0));
    opening.monster_events = vec![
        MonsterEvent::default(),
        MonsterEvent {
            time: END_OF_EVENTS,
            ..MonsterEvent::default()
        },
    ];
    opening.scroll = 5;
    opening.monster_slots[0] = MonsterSlot {
        active: 1,
        frame: 13,
        count: 1,
    };
    opening_do_monsters(&mut opening, &mut DrawnCase::PLAIN.system());
}

#[test]
#[should_panic(expected = "map_draw_square reads byte 36 of a map plane that holds 36")]
fn a_square_past_the_map_is_refused() {
    let case = map_square_case(&mut Dice(1), 0);
    let mut game = case.drawn.game();
    set_up_drawn_map(&case, &mut game);
    game.drawn_squares.region_feature_position = DRAWN_MAP_SQUARES;
    map_draw_square(&mut game, &mut case.drawn.system(), false);
}

/// Matches `oracle/groups/window_system.c`.
const CONSTRUCTION_COLONIES: usize = 4;
const FIRST_UNIT_NAME_TEXT: i16 = 40;
const CONSTRUCTION_BUILDING_SALT: usize = 211;
const CONSTRUCTION_UNIT_TYPE_SALT: usize = 223;
const CONSTRUCTION_COLONY_SALT: usize = 227;
const NO_PRODUCTION_TITLE: usize = 5;
const MISC_NOTHING_WORD: usize = 32;
const MISC_COMPLETE_WORD: usize = 127;
const TOOLS_GOODS: usize = 14;
const HAMMERS_GOODS: usize = 16;
const CONSTRUCTION_ITEMS: usize = 4;
const SMALL_FIRST_LETTER: u8 = b'q';

/// Fills each record's bytes with the pattern the oracle gives the whole table.
fn fill_records_with_pattern<const BYTES: usize>(records: &mut [[u8; BYTES]], salt: usize) {
    for (index, record) in records.iter_mut().enumerate() {
        for (byte, value) in record.iter_mut().enumerate() {
            *value = pattern_byte(index * BYTES + byte, salt);
        }
    }
}

/// A colony screen showing `colony`, which has put in `hammers`, and adding `items` in turn.
struct ConstructionCase {
    colony: i16,
    hammers: i16,
    items: [i16; CONSTRUCTION_ITEMS],
}

impl ConstructionCase {
    fn game(&self) -> Game {
        use colonization_rules::colony::HAMMERS_OFFSET;

        let mut game = DrawnCase::PLAIN.game();
        let mut buildings: Vec<_> = game.buildings.iter().map(|building| building.0).collect();
        fill_records_with_pattern(&mut buildings, CONSTRUCTION_BUILDING_SALT);
        for (number, (building, bytes)) in game.buildings.iter_mut().zip(buildings).enumerate() {
            building.0 = bytes;
            building.0[0..2].copy_from_slice(&(number as i16).to_le_bytes());
        }
        let mut unit_types: Vec<_> = game.unit_types.iter().map(|kind| kind.0).collect();
        fill_records_with_pattern(&mut unit_types, CONSTRUCTION_UNIT_TYPE_SALT);
        for (number, (unit_type, bytes)) in game.unit_types.iter_mut().zip(unit_types).enumerate() {
            unit_type.0 = bytes;
            let name = FIRST_UNIT_NAME_TEXT + number as i16;
            unit_type.0[0..2].copy_from_slice(&name.to_le_bytes());
        }
        let pool = game
            .text_pool
            .heap
            .memory
            .as_mut()
            .expect("the texts are stored");
        pool[0] = SMALL_FIRST_LETTER;
        game.data_words.colony_titles[NO_PRODUCTION_TITLE] = 1;
        game.misc_words[MISC_COMPLETE_WORD] = 2;
        game.misc_words[MISC_NOTHING_WORD] = 3;
        game.goods_name_words[TOOLS_GOODS] = 4;
        game.goods_name_words[HAMMERS_GOODS] = 5;
        let mut colonies: Vec<_> = game.colonies[..CONSTRUCTION_COLONIES]
            .iter()
            .map(|colony| colony.0)
            .collect();
        fill_records_with_pattern(&mut colonies, CONSTRUCTION_COLONY_SALT);
        for (colony, bytes) in game.colonies.iter_mut().zip(colonies) {
            colony.0 = bytes;
        }
        let shown = self.colony as usize;
        game.colonies[shown].0[HAMMERS_OFFSET..HAMMERS_OFFSET + 2]
            .copy_from_slice(&self.hammers.to_le_bytes());
        game.current.colony_requested = self.colony;
        game
    }

    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        extend_with_script(&mut bytes, &Script::of(&[]));
        for number in [self.colony, self.hammers].iter().chain(&self.items) {
            bytes.extend(number.to_le_bytes());
        }
        bytes
    }

    fn stays_within_16_bits(&self) -> bool {
        let game = self.game();
        self.items.iter().all(|item| {
            let cost = i32::from(get_production_cost(&game, *item).hammers);
            i16::try_from(cost - i32::from(self.hammers)).is_ok()
        })
    }

    fn ported_answer(&self) -> Vec<u8> {
        let script = Script::of(&[]);
        let mut system = script_system(&script);
        let mut popup = scripted_popup(&script);
        let game = self.game();
        let colony_window = ColonyWindow {
            colony: self.colony,
            panel: 0,
        };
        for item in self.items {
            colony_win_build_list_add(&game, &mut system, &colony_window, &mut popup, item);
        }
        scripted_popup_answer(&popup)
    }
}

/// Every construction item and those on each side of them, in each colony, with no hammers
/// put in, some, more than any item costs, and fewer than none.
///
/// Left out: cases where an item's cost less the hammers put in leaves 16 bits, which the
/// oracle's 32-bit int works out differently from the original's.
#[test]
fn colony_win_build_list_add_matches_the_original() {
    const ITEMS: std::ops::RangeInclusive<i16> = -2..=50;
    const HAMMERS_PUT_IN: [i16; 4] = [0, 40, i16::MAX, -300];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let items: Vec<i16> = ITEMS.collect();
    for colony in 0..CONSTRUCTION_COLONIES as i16 {
        for hammers in HAMMERS_PUT_IN {
            for chunk in items.chunks(CONSTRUCTION_ITEMS) {
                let mut case_items = [-1; CONSTRUCTION_ITEMS];
                case_items[..chunk.len()].copy_from_slice(chunk);
                let case = ConstructionCase {
                    colony,
                    hammers,
                    items: case_items,
                };
                if !case.stays_within_16_bits() {
                    continue;
                }
                oracle_input.extend(case.oracle_input());
                ported_results.extend(case.ported_answer());
            }
        }
    }
    assert_matches_original("ColonyWin_build_list_add", &oracle_input, &ported_results);
}

const SHIP_PICTURE: i16 = 0x800;
const REFRESH_SCROLLS: [i16; 9] = [0, 1, 0x100, 0x4ff, 0x500, 0x501, 0x600, -0x100, 0x7fff];

fn refresh_case(dice: &mut Dice, number: usize) -> DrawnCase {
    DrawnCase {
        numbers: [
            REFRESH_SCROLLS[number % REFRESH_SCROLLS.len()],
            dice.pick(&[0, 0x1e0, 0x3ff, -0x20]),
            dice.pick(&[0, 0xa0, -0x10]),
            dice.pick(&[0, 1]),
            dice.pick(&[0, 1, -1]),
            dice.pick(&[0, 1]),
        ],
        ..DrawnCase::PLAIN
    }
}

fn opening_to_refresh(case: &DrawnCase) -> Opening {
    let [scroll, ship_x, ship_y, has_ship, sound_played, _] = case.numbers;
    let mut ship = [Sprite::EMPTY];
    number_pictures(&mut ship, SHIP_PICTURE);
    Opening {
        window: Port {
            window: WindowRef(case.window),
            ..Port::default()
        },
        scene: Port {
            window: WindowRef(case.surface),
            ..Port::default()
        },
        scroll,
        ship_sprite: (has_ship != 0).then_some(ship[0]),
        ship_x,
        ship_y,
        sound_played: sound_played != 0,
        ..blank_opening()
    }
}

/// Takes the tracks played out of the calls noted, as the oracle notes them apart: how many
/// there were and the last.
fn take_tracks_played(system: &mut NotingSystem) -> (i16, i16) {
    let tracks: Vec<i16> = system
        .calls
        .iter()
        .filter(|noted| matches!(noted.call, SystemCall::PlayCdTrack))
        .map(|noted| noted.numbers[0])
        .collect();
    system
        .calls
        .retain(|noted| !matches!(noted.call, SystemCall::PlayCdTrack));
    (tracks.len() as i16, tracks.last().copied().unwrap_or(0))
}

/// Scrolls below -0x7000 are left out: there the band's shift nears 0x7fff, past which the
/// 1995 program's 16-bit sums wrap and the oracle's 32-bit ones do not.
#[test]
fn opening_refresh_update_port_matches_the_original() {
    const CASES: usize = 900;

    let mut dice = Dice(0x25);
    let cases: Vec<DrawnCase> = (0..CASES)
        .map(|number| refresh_case(&mut dice, number))
        .collect();
    assert_drawn_with_more_as_the_original(
        "Opening_RefreshUpdatePort",
        &cases,
        |case, game, system| {
            set_up_the_disc(game, case);
            opening_refresh_update_port(game, &opening_to_refresh(case), system);
            answer_with_tracks_played(game, system)
        },
    );
}

/// The game's disc is in the drive and no other is; tunes are played as the case says.
fn set_up_the_disc(game: &mut Game, case: &DrawnCase) {
    game.background_music_on = case.numbers[5];
    game.is_game_disc_in_drive = true;
    game.is_other_disc_in_drive = false;
}

fn answer_with_tracks_played(game: &Game, system: &mut NotingSystem) -> ([i16; 2], Vec<u8>) {
    let (tracks_played, last_track) = take_tracks_played(system);
    (
        [last_track, i16::from(game.is_game_disc_in_drive)],
        tracks_played.to_le_bytes().to_vec(),
    )
}

type OpeningAnswer = fn(&mut Game, &mut Opening, &mut NotingSystem);

const OPENING_STATES: [i16; 7] = [NOT_STARTED, 0, 1, 2, 3, LAST_SCENE, 5];

fn assert_opening_answered_as_the_original(routine: &str, answer: OpeningAnswer) {
    const CASES: usize = 700;

    let mut dice = Dice(routine.len() as u32);
    let cases: Vec<DrawnCase> = (0..CASES)
        .map(|number| {
            let mut case = refresh_case(&mut dice, number);
            case.more[0] = OPENING_STATES[number % OPENING_STATES.len()];
            case
        })
        .collect();
    assert_drawn_with_more_as_the_original(routine, &cases, |case, game, system| {
        set_up_the_disc(game, case);
        let mut opening = Opening {
            state: case.more[0],
            ..opening_to_refresh(case)
        };
        answer(game, &mut opening, system);
        let (numbers, mut more) = answer_with_tracks_played(game, system);
        more.extend([opening.skip as u8, opening.sequence_done as u8]);
        (numbers, more)
    });
}

#[test]
fn opening_opening_keys_matches_the_original() {
    assert_opening_answered_as_the_original("Opening_OpeningKeys", |game, opening, system| {
        opening_opening_keys(game, opening, system)
    });
}

#[test]
fn opening_opening_mouse_matches_the_original() {
    assert_opening_answered_as_the_original("Opening_OpeningMouse", |game, opening, system| {
        opening_opening_mouse(game, opening, system)
    });
}

const HIGHLIGHT_REGIONS: usize = 8;
const HIGHLIGHTED_PICTURE: usize = 0x10;
const NEIGHBOURING_PICTURE: usize = 0x40;
const HIGHLIGHT_ARENA_BYTES: usize = 0x80;
const PICTURE_BEFORE: i16 = 1;
const PICTURE_AFTER: i16 = 2;
const TEXT_COLOR_NUMBER: usize = HIGHLIGHT_REGIONS;

/// The highlighted picture's answer is kept within the regions the popup has: its region,
/// and the one after it where there is a picture after it.
fn highlight_case(dice: &mut Dice) -> DrawnCase {
    let neighbours = dice.roll(4) as i16;
    let last_answer = if neighbours & PICTURE_AFTER != 0 {
        HIGHLIGHT_REGIONS - 1
    } else {
        HIGHLIGHT_REGIONS
    };
    let left = dice.pick(&[0, 7, 0x100, -3]);
    let top = dice.pick(&[0, 9, 0x80, -1]);
    let mut more = [0; 10];
    for region in more.iter_mut().take(HIGHLIGHT_REGIONS) {
        *region = dice.pick(&[0, 0x31, 0x77, -2]);
    }
    more[TEXT_COLOR_NUMBER] = dice.roll(0x100) as i16;
    DrawnCase {
        numbers: [
            1 + dice.roll(last_answer as u32) as i16,
            left,
            top,
            left + dice.pick(&[0, 1, 0x20, 0x41]),
            top + dice.pick(&[0, 1, 0x20, 0x41]),
            neighbours,
        ],
        more,
        ..DrawnCase::PLAIN
    }
}

fn place_in(memory: &mut [u8], place: usize, held: Option<usize>) {
    memory[place..place + HELD_PLACE_BYTES].copy_from_slice(&held_place_bytes(held));
}

/// Regions of pictures with the given handles, and the controls that hold them.
fn regions_with_handles(handles: &[i16]) -> (Controls, MadeControls<Region>) {
    let mut controls = Controls::default();
    let regions = controls.make_controls(handles.len(), |control, _| {
        sregion_ctor_1050_8908(control);
    });
    for (index, &handle) in handles.iter().enumerate() {
        controls.change_at(regions.address_of(index), "the check", |control| {
            control.system_window = handle;
        });
    }
    (controls, regions)
}

fn highlighted_popup(case: &DrawnCase) -> (Controls, Popup) {
    let (controls, regions) = regions_with_handles(&case.more[..HIGHLIGHT_REGIONS]);
    let [answer, left, top, right, bottom, neighbours] = case.numbers;
    let mut memory = vec![0; HIGHLIGHT_ARENA_BYTES];
    for (index, edge) in [left, top, right, bottom].into_iter().enumerate() {
        let place = HIGHLIGHTED_PICTURE + PICTURE_AREA + 2 * index;
        memory[place..place + 2].copy_from_slice(&edge.to_le_bytes());
    }
    let neighbour = |bit: i16| (neighbours & bit != 0).then_some(NEIGHBOURING_PICTURE);
    place_in(
        &mut memory,
        HIGHLIGHTED_PICTURE + PICTURE_PREVIOUS,
        neighbour(PICTURE_BEFORE),
    );
    place_in(
        &mut memory,
        HIGHLIGHTED_PICTURE + PICTURE_NEXT,
        neighbour(PICTURE_AFTER),
    );
    let popup = Popup {
        result: answer,
        current_picture: Some(HIGHLIGHTED_PICTURE),
        arena: Heap::locked_over(memory),
        saved: Port {
            window: WindowRef(case.surface),
            ..Port::default()
        },
        window: PopupWindow {
            port: Port {
                window: WindowRef(case.window),
                ..Port::default()
            },
            ..PopupWindow::default()
        },
        regions: Some(regions),
        ..Popup::default()
    };
    (controls, popup)
}

fn highlight_cases(routine: &str) -> Vec<DrawnCase> {
    const CASES: usize = 1000;

    let mut dice = Dice(routine.len() as u32);
    (0..CASES).map(|_| highlight_case(&mut dice)).collect()
}

#[test]
fn draw_sprite_square_matches_the_original() {
    let cases = highlight_cases("DrawSpriteSquare");
    assert_drawn_as_the_original("DrawSpriteSquare", &cases, |case, game, system| {
        game.text_color = case.more[TEXT_COLOR_NUMBER] as u8;
        let (controls, popup) = highlighted_popup(case);
        draw_sprite_square(game, &controls, &popup, system);
        NO_NUMBERS
    });
}

#[test]
fn redraw_sprite_square_matches_the_original() {
    let cases = highlight_cases("RedrawSpriteSquare");
    assert_drawn_as_the_original("RedrawSpriteSquare", &cases, |case, _game, system| {
        let (controls, popup) = highlighted_popup(case);
        redraw_sprite_square(&controls, &popup, system);
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "RedrawSpriteSquare shows the region of picture 0 of 8")]
fn a_popup_answer_before_its_first_region_is_refused() {
    let case = DrawnCase {
        numbers: [0, 0, 0, 1, 1, 0],
        ..DrawnCase::PLAIN
    };
    let (controls, popup) = highlighted_popup(&case);
    redraw_sprite_square(&controls, &popup, &mut case.system());
}

#[test]
#[should_panic(expected = "RedrawSpriteSquare is given a popup with no current picture")]
fn a_popup_without_a_current_picture_is_refused() {
    let case = DrawnCase {
        numbers: [1, 0, 0, 1, 1, 0],
        ..DrawnCase::PLAIN
    };
    let (controls, popup) = highlighted_popup(&case);
    let popup = Popup {
        current_picture: None,
        ..popup
    };
    redraw_sprite_square(&controls, &popup, &mut case.system());
}

const PORTRAIT_PICTURE: i16 = 0x900;
/// Every number each kind of portrait tells apart, and some past them.
const PORTRAIT_NUMBERS: [i16; 12] = [NO_PORTRAIT, 0, 1, 2, 3, 4, 5, 6, 8, 9, 0x7f, -2];

fn portrait_case(dice: &mut Dice) -> DrawnCase {
    let mut more = [0; 10];
    more[0] = dice.pick(&[0, 1, 0x1c1, -0x81, 0x7fff]);
    let often_none = |dice: &mut Dice| {
        if dice.one_in(3) {
            dice.pick(&PORTRAIT_NUMBERS)
        } else {
            NO_PORTRAIT
        }
    };
    DrawnCase {
        numbers: [
            often_none(dice),
            often_none(dice),
            dice.pick(&PORTRAIT_NUMBERS),
            dice.pick(&[0, 0x31, -0x20]),
            dice.pick(&[0, 0x47, -5]),
            dice.pick(&[0, 0x103, -1]),
        ],
        more,
        ..DrawnCase::PLAIN
    }
}

fn popup_with_portrait(case: &DrawnCase) -> Popup {
    let [_, _, _, box_left, box_top, box_width] = case.numbers;
    let mut portrait = [Sprite::EMPTY];
    number_pictures(&mut portrait, PORTRAIT_PICTURE);
    Popup {
        window: PopupWindow {
            port: Port {
                window: WindowRef(case.window),
                ..Port::default()
            },
            ..PopupWindow::default()
        },
        window_width: case.more[0],
        box_left,
        box_top,
        box_width,
        portrait: portrait[0],
        ..Popup::default()
    }
}

#[test]
fn popup_draw_dude_matches_the_original() {
    const CASES: usize = 2000;

    let mut dice = Dice(0x5e);
    let cases: Vec<DrawnCase> = (0..CASES).map(|_| portrait_case(&mut dice)).collect();
    assert_drawn_as_the_original("Popup_DrawDude", &cases, |case, game, system| {
        [game.popup_figure, game.popup_nation, game.popup_tribe] =
            [case.numbers[0], case.numbers[1], case.numbers[2]];
        popup_draw_dude(game, &popup_with_portrait(case), system);
        NO_NUMBERS
    });
}

/// Matches `oracle/groups/window_system.c`.
const WINDOW_TILE_PICTURE: i16 = 0x910;
const BACKGROUND_TILE_PICTURE: i16 = 0x920;
/// The tribe whose portrait is drawn as a framed popup fills its window.
const FILLED_PORTRAIT_TRIBE: i16 = 5;

/// Ports stay small enough that every call they make is among those noted.
#[test]
fn popup_fill_area_matches_the_original() {
    const CASES: usize = 2000;
    const PORT_WIDTHS: [i16; 11] = [-5, 0, 3, 4, 6, 7, 40, 64, 65, 130, 200];
    const PORT_HEIGHTS: [i16; 9] = [-1, 0, 3, 6, 7, 47, 50, 100, 150];

    let mut dice = Dice(0xf111);
    let cases: Vec<DrawnCase> = (0..CASES)
        .map(|_| {
            let mut case = portrait_case(&mut dice);
            if dice.one_in(2) {
                case.numbers[2] = FILLED_PORTRAIT_TRIBE;
            }
            case.more[1] = dice.pick(&[0, 0x40, -3, 0x7fff]);
            case.more[2] = dice.pick(&[0, 1, -1, 0x100]);
            case.more[3] = dice.pick(&PORT_WIDTHS);
            case.more[4] = dice.pick(&PORT_HEIGHTS);
            case
        })
        .collect();
    assert_drawn_as_the_original("Popup_fill_area", &cases, |case, game, system| {
        [game.popup_figure, game.popup_nation, game.popup_tribe] =
            [case.numbers[0], case.numbers[1], case.numbers[2]];
        let mut background_tile = [Sprite::EMPTY];
        number_pictures(&mut background_tile, BACKGROUND_TILE_PICTURE);
        game.background_tile = background_tile[0];
        let mut window_tile = [Sprite::EMPTY];
        number_pictures(&mut window_tile, WINDOW_TILE_PICTURE);
        let mut popup = popup_with_portrait(case);
        popup.box_height = case.more[1];
        popup.framed = case.more[2];
        popup.window.port.width = case.more[3];
        popup.window.port.height = case.more[4];
        popup.tile = window_tile[0];
        popup_fill_area(game, &popup, system);
        NO_NUMBERS
    });
}

#[test]
fn popup_done_matches_the_original() {
    const FLAGS: [i16; 6] = [0, ANSWERED_FLAG, 1, 0x3ff, -1, 0x7bff];

    let cases: Vec<DrawnCase> = FLAGS
        .iter()
        .flat_map(|&flags| {
            [0, 1, -1].into_iter().flat_map(move |running| {
                [0, 0x4d2].map(|modal_window| DrawnCase {
                    numbers: [flags, running, modal_window, 0, 0, 0],
                    ..DrawnCase::PLAIN
                })
            })
        })
        .collect();
    assert_drawn_with_more_as_the_original("popup_done", &cases, |case, game, _system| {
        let [flags, running, modal_window, ..] = case.numbers;
        let mut popup = Popup {
            flags,
            ..Popup::default()
        };
        popup.window.events.running = running;
        game.modal_window = WindowRef(modal_window as u16 as u32);
        popup_done(game, &mut popup);
        (
            [popup.flags, popup.window.events.running],
            game.modal_window.0.to_le_bytes().to_vec(),
        )
    });
}

const KEYED_PICTURE_IDS: [i16; 5] = [3, 1, 5, 2, 4];
const KEYED_PICTURE_SPACING: i16 = 0x20;
const KEYED_PICTURE_TOP: i16 = 5;
const KEYED_PICTURE_SIZE: i16 = 0x18;
const FIRST_KEYED_PICTURE: usize = 0x10;
const KEYED_PICTURE_BYTES: usize = 0x20;
const KEYED_ARENA_BYTES: usize = 0x100;
const SAVED_SURFACE: u32 = 0x5afe;
const MODAL_WINDOW: u32 = 0x4d2;
const KEYED_WINDOW_HEIGHT: i16 = 0x1e0;
/// Every key the routine tells apart, and some it does not.
const POPUP_KEYS: [i16; 8] = [0xd2, BACK_KEY, 0xc0, 0xa2, 0xc1, 0xd3, 0x41, 0];
const BACK_KEY: i16 = 0xa8;

fn keyed_picture_place(picture: usize) -> usize {
    FIRST_KEYED_PICTURE + picture * KEYED_PICTURE_BYTES
}

/// Answers are kept where the highlight's regions are: before a move, the picture the
/// answer counts and its neighbours; after it, those of the picture moved to.
fn key_case(dice: &mut Dice, number: usize) -> DrawnCase {
    let count = dice.roll(KEYED_PICTURE_IDS.len() as u32 + 1) as i16;
    let mut case = highlight_case(dice);
    case.numbers = [
        1 + dice.roll(HIGHLIGHT_REGIONS as u32 - 1) as i16,
        POPUP_KEYS[number % POPUP_KEYS.len()],
        count,
        dice.roll(count.max(1) as u32) as i16,
        dice.pick(&[0, 0, 0, 1, 3]),
        dice.pick(&[0, 0x41, -7]),
    ];
    case
}

fn put_number(memory: &mut [u8], place: usize, number: i16) {
    memory[place..place + 2].copy_from_slice(&number.to_le_bytes());
}

/// The popup's block, holding its pictures as `Popup_sprite` links them.
fn keyed_memory(case: &DrawnCase) -> Vec<u8> {
    let [_, _, count, _, _, first_left] = case.numbers;
    let count = count as usize;
    let mut memory = vec![0; KEYED_ARENA_BYTES];
    for (picture, &id) in KEYED_PICTURE_IDS.iter().enumerate().take(count) {
        let place = keyed_picture_place(picture);
        let left = first_left + picture as i16 * KEYED_PICTURE_SPACING;
        put_number(&mut memory, place + PICTURE_ID, id);
        let edges = [
            left,
            KEYED_PICTURE_TOP,
            left + KEYED_PICTURE_SIZE,
            KEYED_PICTURE_TOP + KEYED_PICTURE_SIZE,
        ];
        for (index, edge) in edges.into_iter().enumerate() {
            put_number(&mut memory, place + PICTURE_AREA + 2 * index, edge);
        }
        let next = (picture + 1 < count).then(|| keyed_picture_place(picture + 1));
        let previous = keyed_picture_place(if picture > 0 { picture - 1 } else { count - 1 });
        place_in(&mut memory, place + PICTURE_NEXT, next);
        place_in(&mut memory, place + PICTURE_PREVIOUS, Some(previous));
    }
    memory
}

fn keyed_popup(case: &DrawnCase) -> (Controls, Popup) {
    let [answer, _, count, current, item_count, _] = case.numbers;
    let (controls, regions) = regions_with_handles(&case.more[..HIGHLIGHT_REGIONS]);
    let has_pictures = count > 0;
    let mut popup = Popup {
        result: answer,
        item_count,
        first_picture: has_pictures.then(|| keyed_picture_place(0)),
        current_picture: has_pictures.then(|| keyed_picture_place(current as usize)),
        arena: Heap::locked_over(keyed_memory(case)),
        saved: Port {
            window: WindowRef(SAVED_SURFACE),
            ..Port::default()
        },
        regions: Some(regions),
        ..Popup::default()
    };
    popup.window.port = Port {
        bounds: Rect {
            left: 0,
            top: 0,
            right: case.port_width,
            bottom: KEYED_WINDOW_HEIGHT,
        },
        ..case.port()
    };
    popup.window.screen.window = WindowRef(case.window);
    popup.window.events.running = 1;
    (controls, popup)
}

fn current_picture_number(popup: &Popup) -> i16 {
    popup.current_picture.map_or(-1, |place| {
        ((place - FIRST_KEYED_PICTURE) / KEYED_PICTURE_BYTES) as i16
    })
}

#[test]
fn key_click_matches_the_original() {
    const CASES: usize = 2400;

    let mut dice = Dice(0x2dcb);
    let cases: Vec<DrawnCase> = (0..CASES)
        .map(|number| key_case(&mut dice, number))
        .collect();
    assert_drawn_with_more_as_the_original("key_click", &cases, |case, game, system| {
        game.text_color = case.more[TEXT_COLOR_NUMBER] as u8;
        game.modal_window = WindowRef(MODAL_WINDOW);
        let (controls, mut popup) = keyed_popup(case);
        key_click(game, &controls, &mut popup, system, case.numbers[1]);
        let mut more = popup.flags.to_le_bytes().to_vec();
        more.extend(popup.window.events.running.to_le_bytes());
        more.extend(game.modal_window.0.to_le_bytes());
        ([popup.result, current_picture_number(&popup)], more)
    });
}

#[test]
#[should_panic(expected = "key_click steps back from a picture with none before it")]
fn stepping_back_from_a_picture_with_none_before_it_is_refused() {
    let case = DrawnCase {
        numbers: [1, BACK_KEY, 2, 0, 0, 0],
        ..DrawnCase::PLAIN
    };
    let mut memory = keyed_memory(&case);
    place_in(&mut memory, keyed_picture_place(0) + PICTURE_PREVIOUS, None);
    let (controls, popup) = keyed_popup(&case);
    let mut popup = Popup {
        arena: Heap::locked_over(memory),
        ..popup
    };
    key_click(
        &mut case.game(),
        &controls,
        &mut popup,
        &mut case.system(),
        BACK_KEY,
    );
}

const CLICKED_ITEM_IDS: [i16; 5] = [7, -1, 0, 0x7fff, 2];
const FIRST_CLICKED_ITEM: usize = 0x10;
const CLICKED_ITEM_BYTES: usize = 0x12;
const CLICKED_ARENA_BYTES: usize = 0x80;

fn clicked_item_place(item: usize) -> usize {
    FIRST_CLICKED_ITEM + item * CLICKED_ITEM_BYTES
}

fn clicked_popup(case: &DrawnCase) -> Popup {
    let [count, _, _, answer, ..] = case.numbers;
    let count = count as usize;
    let mut memory = vec![0; CLICKED_ARENA_BYTES];
    for (item, &id) in CLICKED_ITEM_IDS.iter().enumerate().take(count) {
        let place = clicked_item_place(item);
        put_number(&mut memory, place + ITEM_ID, id);
        let next = (item + 1 < count).then(|| clicked_item_place(item + 1));
        place_in(&mut memory, place + ITEM_NEXT, next);
    }
    let mut popup = Popup {
        result: answer,
        first_item: (count > 0).then(|| clicked_item_place(0)),
        arena: Heap::locked_over(memory),
        ..Popup::default()
    };
    popup.window.events.running = 1;
    popup
}

#[test]
fn radio_double_click_matches_the_original() {
    let cases: Vec<DrawnCase> = (0..=CLICKED_ITEM_IDS.len() as i16)
        .flat_map(|count| {
            (-2..=6).flat_map(move |position| {
                [0, 1].map(|is_current| DrawnCase {
                    numbers: [count, position, is_current, 0x2a, 0, 0],
                    ..DrawnCase::PLAIN
                })
            })
        })
        .collect();
    assert_drawn_with_more_as_the_original("radio_double_click", &cases, |case, game, _| {
        let [_, position, is_current, ..] = case.numbers;
        game.modal_window = WindowRef(MODAL_WINDOW);
        let mut popup = clicked_popup(case);
        radio_double_click(game, (is_current != 0).then_some(&mut popup), position);
        let mut more = popup.window.events.running.to_le_bytes().to_vec();
        more.extend(game.modal_window.0.to_le_bytes());
        ([popup.result, popup.flags], more)
    });
}

const FIRST_POPUP_BUTTON_ID: i16 = 100;
/// How many items a popup that says it has none is given all the same.
const UNCOUNTED_ITEMS: i16 = 3;
const IS_CURRENT_NUMBER: usize = BUTTON_SLOTS;
const HAS_RADIOS_NUMBER: usize = BUTTON_SLOTS + 1;
const ANSWER_NUMBER: usize = BUTTON_SLOTS + 2;
const EXTRA_BUTTON_NUMBER: usize = BUTTON_SLOTS + 3;
/// The flags the routine tells apart: none, check boxes, a list, both, help asked for.
const BUTTON_POPUP_FLAGS: [i16; 5] = [0, 4, 0x1000, 0x1004, 0x80];

/// The button pressed is one of the popup's own, a slot it has room for, or one past them.
fn button_case(dice: &mut Dice) -> DrawnCase {
    let button_count = dice.roll(BUTTON_SLOTS as u32 + 1) as i16;
    let slot = dice.roll(BUTTON_SLOTS as u32 + 2) as i16;
    let mut more = [0; 10];
    for command in more.iter_mut().take(BUTTON_SLOTS) {
        *command = dice.pick(&[0, 1, 2, 3, -1]);
    }
    more[IS_CURRENT_NUMBER] = dice.pick(&[1, 1, 1, 0]);
    more[HAS_RADIOS_NUMBER] = 1;
    more[ANSWER_NUMBER] = dice.pick(&[0x2a, -1, 0]);
    more[EXTRA_BUTTON_NUMBER] = dice.pick(&[0, 2]);
    DrawnCase {
        numbers: [
            FIRST_POPUP_BUTTON_ID + slot,
            button_count,
            dice.pick(&[0, 1, 2, 5]),
            dice.pick(&[0, 0, 1, 3, 5, 7]),
            dice.pick(&BUTTON_POPUP_FLAGS),
            dice.pick(&[-1, 0, 1, 2, 4, 6]),
        ],
        more,
        ..DrawnCase::PLAIN
    }
}

fn button_popup(case: &DrawnCase) -> Popup {
    let [_, button_count, picture_count, item_count, flags, chosen_item] = case.numbers;
    let listed_items = if item_count == 0 {
        UNCOUNTED_ITEMS
    } else {
        item_count.clamp(0, CLICKED_ITEM_IDS.len() as i16)
    };
    let listed = DrawnCase {
        numbers: [listed_items, 0, 0, case.more[ANSWER_NUMBER], 0, 0],
        ..DrawnCase::PLAIN
    };
    let mut popup = clicked_popup(&listed);
    popup.button_count = button_count;
    popup.picture_count = picture_count;
    popup.item_count = item_count;
    popup.flags = flags;
    for (slot, button) in popup.buttons.iter_mut().enumerate() {
        button.command = case.more[slot];
    }
    popup.radios = (case.more[HAS_RADIOS_NUMBER] != 0).then(|| MadeControl {
        address: FarPointer::default(),
        part: RadioSet {
            current_item: chosen_item,
            ..RadioSet::default()
        },
    });
    popup.extra_button_chosen = case.more[EXTRA_BUTTON_NUMBER];
    popup
}

#[test]
fn button_click_matches_the_original() {
    const CASES: usize = 3000;

    let mut dice = Dice(0x64);
    let cases: Vec<DrawnCase> = (0..CASES).map(|_| button_case(&mut dice)).collect();
    assert_drawn_with_more_as_the_original("button_click", &cases, |case, game, _| {
        game.modal_window = WindowRef(MODAL_WINDOW);
        let mut popup = button_popup(case);
        let is_current = case.more[IS_CURRENT_NUMBER] != 0;
        button_click(game, is_current.then_some(&mut popup), case.numbers[0]);
        let mut more = popup.extra_button_chosen.to_le_bytes().to_vec();
        more.extend(popup.window.events.running.to_le_bytes());
        more.extend(game.modal_window.0.to_le_bytes());
        ([popup.result, popup.flags], more)
    });
}

#[test]
#[should_panic(expected = "button_click reads button slot -1 of 6")]
fn a_button_before_the_popup_s_first_is_refused() {
    let mut case = button_case(&mut Dice(1));
    case.numbers[0] = FIRST_POPUP_BUTTON_ID - 1;
    case.numbers[1] = 1;
    button_click(
        &mut case.game(),
        Some(&mut button_popup(&case)),
        case.numbers[0],
    );
}

#[test]
#[should_panic(expected = "button_click reads the radio buttons of a popup with none")]
fn a_popup_choosing_by_radio_without_radio_buttons_is_refused() {
    let mut case = button_case(&mut Dice(1));
    case.numbers = [FIRST_POPUP_BUTTON_ID, 1, 0, 1, 0, 0];
    case.more[0] = 0;
    case.more[HAS_RADIOS_NUMBER] = 0;
    button_click(
        &mut case.game(),
        Some(&mut button_popup(&case)),
        case.numbers[0],
    );
}

/// Matches `oracle/groups/window_system.c`.
const FIRST_FLAG_NUMBER: i16 = 0x100;
const FLAG_SPRITE_NUMBER: i16 = 0x200;
const ICON_SPRITE_NUMBER: i16 = 0x201;
const ICON_PORT_SURFACE: WindowRef = WindowRef(0x5050);
const PIECE_ORDER_LETTERS: &[u8; 13] = b"-SFTGLBPRX+W7";
const SECOND_UNIT_BELOW: i16 = 1;
const SECOND_UNIT_ABOVE: i16 = 2;
const UNIT_CONDITION_OFFSET: usize = 4;
const UNIT_TYPE_ICON_OFFSET: usize = 2;
const UNIT_TYPE_DEFENCE_OFFSET: usize = 5;
const UNIT_COUNTER_OFFSET: usize = 22;
const HEADER_GAME_FLAGS_OFFSET: usize = 2;
const HEADER_VIEW_NATION_OFFSET: usize = 22;
const HEADER_REVEAL_ALL_OFFSET: usize = 34;

/// Sets up the game as the oracle's runner for `PieceDraw` does from a case.
fn put_piece_case_into(game: &mut Game, system: &mut NotingSystem, case: &DrawnCase) {
    let (numbers, more) = (case.numbers, case.more);
    for (kind, unit_type) in game.unit_types.iter_mut().enumerate() {
        unit_type.0[UNIT_TYPE_ICON_OFFSET] = kind as u8;
        unit_type.0[UNIT_TYPE_DEFENCE_OFFSET] = high_byte(more[0]) as u8;
    }
    for (nation, nation_text) in game.nation_texts.iter_mut().enumerate() {
        game.nation_colours[nation] = 0x20 + nation as u8;
        nation_text.set_control(NationControl(high_byte(more[2]) as i8));
    }
    for (tribe, colour) in game.data_tables.tribe_colours.iter_mut().enumerate() {
        *colour = 0x40 + tribe as u8;
    }
    game.data_tables.order_letters = *PIECE_ORDER_LETTERS;
    for (art, flag) in game.flag_art.iter_mut().zip(FIRST_FLAG_NUMBER..) {
        *art = Sprite::EMPTY;
        art.bounds.left = flag;
    }
    game.flag_sprite = Sprite::EMPTY;
    game.flag_sprite.bounds.left = FLAG_SPRITE_NUMBER;
    game.icon_sprite = Sprite::EMPTY;
    game.icon_sprite.bounds.left = ICON_SPRITE_NUMBER;
    game.icon_port.window = ICON_PORT_SURFACE;

    let header = &mut game.header.0;
    header[HEADER_VIEW_NATION_OFFSET..][..2].copy_from_slice(&more[1].to_le_bytes());
    header[HEADER_REVEAL_ALL_OFFSET..][..2].copy_from_slice(&low_byte(more[2]).to_le_bytes());
    header[HEADER_GAME_FLAGS_OFFSET..][..2].copy_from_slice(&more[3].to_le_bytes());
    game.debug_options = more[4];
    system.pair = (more[5], more[6]);
    game.map_size = MapSize {
        width: low_byte(more[9]),
        height: high_byte(more[9]),
    };

    let mut drawn_unit = Unit::BLANK;
    drawn_unit.set_kind(UnitKind(low_byte(numbers[0]) as u8));
    drawn_unit.0[OWNER_AND_FLAGS_OFFSET] = high_byte(numbers[0]) as u8;
    drawn_unit.set_orders(Orders(low_byte(numbers[1]) as u8));
    drawn_unit.set_mission(high_byte(numbers[1]) as i8);
    drawn_unit.set_cargo_count(low_byte(numbers[4]) as u8);
    drawn_unit.0[UNIT_COUNTER_OFFSET] = high_byte(numbers[4]) as u8;
    drawn_unit.set_position(low_byte(numbers[5]) as u8, high_byte(numbers[5]) as u8);
    drawn_unit.0[UNIT_CONDITION_OFFSET] = low_byte(more[0]) as u8;
    drawn_unit.set_unit_above(-1);
    drawn_unit.set_unit_below(-1);
    let mut second_unit = drawn_unit;
    second_unit.set_kind(UnitKind(low_byte(more[7]) as u8));
    second_unit.0[OWNER_AND_FLAGS_OFFSET] = more[8] as u8;
    match high_byte(more[7]) {
        SECOND_UNIT_BELOW => {
            drawn_unit.set_unit_below(1);
            second_unit.set_unit_above(0);
        }
        SECOND_UNIT_ABOVE => {
            drawn_unit.set_unit_above(1);
            second_unit.set_unit_below(0);
        }
        _ => {}
    }
    game.units.records[0] = drawn_unit;
    game.units.records[1] = second_unit;
}

fn draw_piece_case(case: &DrawnCase, game: &mut Game, system: &mut NotingSystem) -> [i16; 2] {
    put_piece_case_into(game, system, case);
    piece_draw(
        game,
        system,
        &case.port(),
        0,
        case.numbers[2],
        case.inside[0],
        case.inside[1],
        case.numbers[3],
    );
    NO_NUMBERS
}

fn draw_piece_noport_case(
    case: &DrawnCase,
    game: &mut Game,
    system: &mut NotingSystem,
) -> [i16; 2] {
    put_piece_case_into(game, system, case);
    game.map_window.port = case.port();
    game.map_window.child = case.frame();
    game.map_window.map.zoom = case.numbers[3];
    piece_draw_noport(
        game,
        system,
        0,
        case.numbers[2],
        case.inside[0],
        case.inside[1],
    );
    NO_NUMBERS
}

/// Kinds, nations past the four powers, orders and the debug flags are each tried beside
/// everything else. Nations past the eight tribes and orders past the thirteen letters are
/// left out: the original reads past its tables for them, and the port refuses them.
fn piece_cases() -> Vec<DrawnCase> {
    const CASES_EACH: usize = 1000;
    const MAP: i16 = 40 | 70 << 8;

    let mut dice = Dice(0x91ec);
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for _ in 0..CASES_EACH {
            let kind = dice.pick(&[
                0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 21, 22,
            ]);
            let nation = dice.roll(12) as i16;
            let owner = nation | dice.pick(&[0, 0, 0x10, 0xa0]);
            let mission = dice.pick(&[0, b'S' as i16, b'7' as i16, b'E' as i16, 0x7f, -1, -0x80]);
            let place = dice.pick(&[(0, 0), (1, 1), (5, 7), (39, 69), (38, 68), (40, 3)]);
            let numbers = [
                byte_pair(kind, owner),
                byte_pair(dice.roll(13) as i16, mission),
                dice.pick(&[0, 0x40, 0x80, 0xc0, 0x20, 0x60]),
                dice.pick(&[0, 0x64, 0x63]),
                byte_pair(
                    dice.pick(&[0, 1, 3, 6, 9, 0xd0]),
                    dice.pick(&[0, 1, 3, 5, 9, 20]),
                ),
                byte_pair(place.0, place.1),
            ];
            let scale = dice.pick(&[(1, 1), (3, 4), (7, 8)]);
            let more = [
                byte_pair(
                    dice.pick(&[0, 0, 0x80, 0x7f, 0xff]),
                    dice.pick(&[0, 1, 2, 5, 8, 20, 30]),
                ),
                dice.pick(&[0, 1, 3, 5, nation, -1]),
                byte_pair(dice.pick(&[0, 1]), dice.pick(&[0, 1, 2])),
                dice.pick(&[0, 0x2000, 0x20, 0x2001]),
                dice.pick(&[0, 8, 7, 0xff]),
                scale.0,
                scale.1,
                byte_pair(dice.pick(&[13, 14, 15, 16, 1]), dice.pick(&[0, 1, 2])),
                dice.roll(12) as i16 | dice.pick(&[0, 0x30]),
                MAP,
            ];
            cases.push(DrawnCase {
                numbers,
                more,
                ..window
            });
        }
    }
    cases
}

#[test]
fn piece_draw_matches_the_original() {
    assert_drawn_as_the_original("PieceDraw", &piece_cases(), draw_piece_case);
}

/// The fourth number is the map window's zoom here.
#[test]
fn piece_draw_noport_matches_the_original() {
    let zoomed_cases: Vec<DrawnCase> = piece_cases()
        .iter()
        .zip([-4, 0, 3].into_iter().cycle())
        .map(|(case, zoom)| {
            let mut numbers = case.numbers;
            numbers[3] = zoom;
            DrawnCase { numbers, ..*case }
        })
        .collect();
    assert_drawn_as_the_original("PieceDraw_noport", &zoomed_cases, draw_piece_noport_case);
}

#[test]
#[should_panic(expected = "PieceDraw reads the colour of nation 12, past the 8 tribes")]
fn a_nation_past_the_tribes_is_refused() {
    let case = DrawnCase {
        numbers: [byte_pair(1, 12), 0, 0, 0, 0, 0],
        more: [0, 0, 0, 0, 0, 1, 1, 0, 0, 0],
        ..DrawnCase::PLAIN
    };
    let mut game = case.game();
    let mut system = case.system();
    draw_piece_case(&case, &mut game, &mut system);
}

#[test]
#[should_panic(expected = "PieceDraw reads the letter of orders 13, past the 13 there are")]
fn orders_past_the_letters_are_refused() {
    let case = DrawnCase {
        numbers: [byte_pair(1, 0), 13, 0, 0, 0, 0],
        more: [0, 0, 0, 0, 0, 1, 1, 0, 0, 0],
        ..DrawnCase::PLAIN
    };
    let mut game = case.game();
    let mut system = case.system();
    draw_piece_case(&case, &mut game, &mut system);
}

/// Matches `oracle/groups/window_system.c`.
const TITLE_BAR_TITLES: [&[u8]; 3] = [b"", b"Map", b"Colony of Jamestown"];
const TITLE_BYTES_OF_A_CHILD: usize = 0x80;

fn draw_title_bar_case(case: &DrawnCase, game: &mut Game, system: &mut NotingSystem) -> [i16; 2] {
    let (port, child, title) = put_title_bar_case_into(game, system, case);
    col_child_draw_title_bar(game, system, &port, &case.screen(), &child, &title);
    NO_NUMBERS
}

/// Sets up the game and the system as the oracle's runner for `ColChild_DrawTitleBar` does,
/// and gives the window's port, the window and its title.
fn put_title_bar_case_into(
    game: &mut Game,
    system: &mut NotingSystem,
    case: &DrawnCase,
) -> (Port, ChildWindow, [u8; TITLE_BYTES_OF_A_CHILD]) {
    let [height, tile_width, tile_height, title_choice, ..] = case.numbers;
    let port = Port {
        height,
        ..case.port()
    };
    let child = ChildWindow {
        tile_width,
        tile_height,
        ..ChildWindow::default()
    };
    let mut title = [0; TITLE_BYTES_OF_A_CHILD];
    let chosen = TITLE_BAR_TITLES[title_choice as usize];
    title[..chosen.len()].copy_from_slice(chosen);
    let [left, top, right, bottom, scale_numerator, scale_denominator, ..] = case.more;
    system.desktop = Rect {
        left,
        top,
        right,
        bottom,
    };
    system.pair = (scale_numerator, scale_denominator);
    let mut background_tile = [Sprite::EMPTY];
    number_pictures(&mut background_tile, BACKGROUND_TILE_PICTURE);
    game.background_tile = background_tile[0];
    (port, child, title)
}

/// Widths and tiles are chosen so no bar is more than about seventy tiles across, the most
/// the comparison takes in calls.
#[test]
fn col_child_draw_title_bar_matches_the_original() {
    const WIDTHS: [i16; 6] = [640, 333, 0, 64, -40, -41];
    const HEIGHTS: [i16; 4] = [0, 1, 200, -5];
    const TILE_WIDTHS: [i16; 6] = [10, 16, 32, 300, 700, -16];
    const TILE_HEIGHTS: [i16; 4] = [0, 15, 16, -3];

    let mut dice = Dice(0x7b1e);
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for port_width in WIDTHS {
            for height in HEIGHTS {
                for tile_width in TILE_WIDTHS {
                    for title in 0..TITLE_BAR_TITLES.len() as i16 {
                        let tile_height = dice.pick(&TILE_HEIGHTS);
                        let clip = [
                            dice.pick(&[0, 2, -7]),
                            dice.pick(&[0, 2, 30]),
                            dice.pick(&[640, 100, 0]),
                            dice.pick(&[480, 30, -1]),
                        ];
                        let scale = dice.pick(&[(1, 1), (3, 4), (7, 8)]);
                        cases.push(DrawnCase {
                            port_width,
                            numbers: [height, tile_width, tile_height, title, 0, 0],
                            more: [
                                clip[0], clip[1], clip[2], clip[3], scale.0, scale.1, 0, 0, 0, 0,
                            ],
                            ..window
                        });
                    }
                }
            }
        }
    }
    assert_drawn_as_the_original("ColChild_DrawTitleBar", &cases, draw_title_bar_case);
}

/// Matches `draw_ColChild_OnSize` in `oracle/groups/window_system.c`.
const WINDOWS_PLACED_FOR_SIZE_CASES: [i16; 3] = [5, 1, 9];
const PARENT_OF_SIZED_WINDOW: (i16, i16) = (600, 400);

/// The parts of a child window whose event is handled, set up as `handle_sized_child_event`
/// in the oracle does.
struct SizedChild {
    port: Port,
    child: ChildWindow,
    title_button: Control,
    title: [u8; TITLE_BYTES_OF_A_CHILD],
}

fn handle_sized_child_event(
    case: &DrawnCase,
    game: &mut Game,
    system: &mut NotingSystem,
    handle_event: impl FnOnce(&mut Game, &mut NotingSystem, &mut SizedChild),
) -> ([i16; 2], Vec<u8>) {
    let (port, mut child, title) = put_title_bar_case_into(game, system, case);
    let [.., button_window, kept_flags] = case.numbers;
    let [.., maximized, kept_under, parent_left, parent_top] = case.more;
    let (resize, repaint) = if low_byte(kept_flags) != 0 {
        (RESIZE_HANDLER, REPAINT_HANDLER)
    } else {
        (Handler::NONE, Handler::NONE)
    };
    child.resize = resize;
    child.repaint = repaint;
    child.saves_placement = high_byte(kept_flags) as i8;
    child.placement_window = kept_under;
    game.prefs = patterned_prefs();
    game.prefs.count = WINDOWS_PLACED_FOR_SIZE_CASES.len() as i16;
    for (entry, placement) in game.prefs.placements.iter_mut().enumerate() {
        placement.window = WINDOWS_PLACED_FOR_SIZE_CASES
            .get(entry)
            .copied()
            .unwrap_or(UNPLACED_WINDOW + entry as i16);
    }
    system.maximized = Some(maximized);
    system.window_size = Some(square(
        parent_left,
        parent_top,
        PARENT_OF_SIZED_WINDOW.0,
        PARENT_OF_SIZED_WINDOW.1,
    ));
    game.event_window = WINDOW_OF_THE_EVENT;
    let mut sized = SizedChild {
        port,
        child,
        title_button: Control {
            system_window: button_window,
            ..Control::default()
        },
        title,
    };
    handle_event(game, system, &mut sized);
    let mut more_answer = Vec::new();
    extend_with_edges(&mut more_answer, sized.child.rect);
    extend_with_prefs(&mut more_answer, &game.prefs);
    (NO_NUMBERS, more_answer)
}

/// The cases of a child window's size change: ports of each width and height, a title bar
/// and frame of tiles and of none; the window with routines for a new size and to paint
/// itself and without; its placement found first, second or third, or not found, and kept
/// or not; the window an icon, maximized, neither, or both; parents in different places.
/// The system's answer for a text's length is also its answer for the window being an
/// icon.
fn sized_child_cases() -> Vec<DrawnCase> {
    const WIDTHS: [i16; 4] = [640, 333, 0, -41];
    const HEIGHTS: [i16; 3] = [0, 200, -5];
    const KEPT_UNDER: [i16; 4] = [5, 1, 9, 4];

    let mut dice = Dice(0x51ce);
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for port_width in WIDTHS {
            for height in HEIGHTS {
                for kept_under in KEPT_UNDER {
                    for has_handlers in [0, 1] {
                        let is_kept = dice.pick(&[0, 1, 0xff]);
                        let tile_width = dice.pick(&[32, 50, 300]);
                        let tile_height = dice.pick(&[32, 60, 481]);
                        let title = dice.pick(&[0, 1, 2]);
                        let size_code = dice.pick(&[0, 1, 2, -1]);
                        cases.push(DrawnCase {
                            port_width,
                            numbers: [
                                height,
                                tile_width,
                                tile_height,
                                title,
                                size_code,
                                byte_pair(has_handlers, is_kept),
                            ],
                            more: [
                                0,
                                0,
                                640,
                                480,
                                1,
                                1,
                                dice.pick(&[0, 1, -1]),
                                kept_under,
                                dice.pick(&[0, 20, -30]),
                                dice.pick(&[0, 9, -4]),
                            ],
                            ..window
                        });
                    }
                }
            }
        }
    }
    cases
}

fn draw_on_size_case(
    case: &DrawnCase,
    game: &mut Game,
    system: &mut NotingSystem,
) -> ([i16; 2], Vec<u8>) {
    let size_code = case.numbers[4];
    handle_sized_child_event(case, game, system, |game, system, sized| {
        col_child_on_size(
            game,
            system,
            &sized.port,
            &case.screen(),
            &mut sized.child,
            &sized.title,
            size_code,
        );
    })
}

#[test]
fn col_child_on_size_matches_the_original() {
    assert_drawn_with_more_as_the_original(
        "ColChild_OnSize",
        &sized_child_cases(),
        draw_on_size_case,
    );
}

#[test]
fn col_child_draw_all_matches_the_original() {
    assert_drawn_with_more_as_the_original(
        "ColChild_DrawAll",
        &sized_child_cases(),
        |case, game, system| {
            handle_sized_child_event(case, game, system, |game, system, sized| {
                col_child_draw_all(
                    game,
                    system,
                    &sized.port,
                    &case.screen(),
                    &mut sized.child,
                    &sized.title_button,
                    &sized.title,
                );
            })
        },
    );
}

/// Matches `oracle/groups/window_system.c`.
const DRAG_KEEPER_SURFACE: u32 = 0x0d0d_0001;

/// The mouse at the corners of the window's inside, past each edge and within it; keepers
/// of even and odd sizes, of no size and away from their corner; the picture at its start
/// and moved on.
fn drag_cases() -> Vec<DrawnCase> {
    const MOUSE_PLACES: [(i16, i16); 7] = [
        (13, 29),
        (601, 417),
        (12, 100),
        (300, 418),
        (200, 28),
        (602, 300),
        (200, 200),
    ];
    const KEEPER_AREAS: [[i16; 4]; 5] = [
        [0, 0, 16, 16],
        [0, 0, 15, 9],
        [0, 0, 1, 1],
        [3, 4, 40, 24],
        [0, 0, 0, 0],
    ];
    const PICTURE_AREAS: [[i16; 4]; 2] = [[0, 0, 1, 1], [100, 90, 116, 106]];
    let mut cases = Vec::new();
    for (picture, (x, y)) in MOUSE_PLACES.into_iter().enumerate() {
        for [left, top, right, bottom] in KEEPER_AREAS {
            for picture_area in PICTURE_AREAS {
                let mut more = [0; 10];
                more[..4].copy_from_slice(&picture_area);
                more[4..8].copy_from_slice(&[picture as i16, 7, 8, 0]);
                cases.push(DrawnCase {
                    numbers: [x, y, left, top, right, bottom],
                    more,
                    ..DrawnCase::PLAIN
                });
            }
        }
    }
    cases
}

fn area_of(edges: &[i16]) -> Rect {
    Rect {
        left: edges[0],
        top: edges[1],
        right: edges[2],
        bottom: edges[3],
    }
}

/// Sets the drag up as the oracle does, lets `handle` handle the case's event for the
/// window, and gives the drag's state afterwards.
fn drag_over_the_window(
    case: &DrawnCase,
    game: &mut Game,
    system: &mut NotingSystem,
    handle: impl FnOnce(&mut Game, &mut NotingSystem, &mut ChildWindow),
) -> Vec<u8> {
    game.icon_drag = IconDrag {
        keeper: picture_on(DRAG_KEEPER_SURFACE),
        keeper_area: area_of(&case.numbers[2..]),
        picture_area: area_of(&case.more),
        picture: game.icon_sprites[case.more[4] as usize],
        dropped_x: case.more[5],
        dropped_y: case.more[6],
    };
    let mut child = ChildWindow {
        rect: area_of(&case.inside),
        dropped: case.more[7],
        ..ChildWindow::default()
    };
    game.event_window = WindowRef(case.window);
    handle(game, system, &mut child);
    let drag = &game.icon_drag;
    [drag.keeper_area, drag.picture_area]
        .iter()
        .flat_map(|area| [area.left, area.top, area.right, area.bottom])
        .chain([drag.dropped_x, drag.dropped_y, child.dropped])
        .flat_map(i16::to_le_bytes)
        .collect()
}

/// Matches `oracle/groups/window_system.c`: how wide the pictures woodcut_show loads are.
fn woodcut_picture_width(resource: i16) -> i16 {
    3 + resource % 11
}

/// Each line of the served WOODCUT text, with the modal wait ended after one task, two and
/// three, and the game's random numbers starting from several states. The lines hold a
/// single letter, two, doubled and outer spaces, an underscore read as a space, and many
/// words.
#[test]
fn woodcut_show_matches_the_original() {
    const ANSWERS: [u32; 3] = [1, 2, 3];
    const RANDOM_STATES: [u32; 3] = [0, 0x56da_ebe3, 0x1234_5678];
    const LINES: i16 = 6;
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for index in 0..LINES {
        for (variant, answer) in ANSWERS.into_iter().enumerate() {
            let random = RANDOM_STATES[(variant + index as usize) % RANDOM_STATES.len()];
            oracle_input.extend(index.to_le_bytes());
            oracle_input.extend(answer.to_le_bytes());
            oracle_input.extend(random.to_le_bytes());

            let mut game = Game::blank();
            game.random.state = random;
            let mut system = noting_system(answer);
            system.pair = (640, 480);
            system.picture_widths = Some(woodcut_picture_width);
            woodcut_show(&mut game, &mut system, &Controls::default(), index);
            ported_results.extend(game.random.state.to_le_bytes());
            extend_with_calls(&mut ported_results, &system);
        }
    }
    assert_matches_original("woodcut_show", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "woodcut_show reads no line for woodcut -1")]
fn woodcut_show_refuses_a_woodcut_below_nought() {
    let mut game = Game::blank();
    let mut system = noting_system(1);
    woodcut_show(&mut game, &mut system, &Controls::default(), -1);
}

/// A case of woodcut, as `oracle/groups/window_system.c` reads it.
struct WoodcutCase {
    index: i16,
    /// The byte of the game before the notes of the woodcuts shown, where woodcut nought
    /// would be noted.
    byte_before: u8,
    shown: u16,
    random: u32,
    ticks: i32,
    music: i16,
    event_music: i16,
    change: i16,
    track_count: i16,
    pending: i16,
    playing: i16,
    mood: i16,
    mood_before: i16,
}

/// Matches the runner of woodcut: the modal wait ends after the first task.
const WOODCUT_TASKS: u32 = 1;

impl WoodcutCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(self.index.to_le_bytes());
        bytes.push(self.byte_before);
        bytes.extend(self.shown.to_le_bytes());
        bytes.extend(WOODCUT_TASKS.to_le_bytes());
        bytes.extend(self.random.to_le_bytes());
        bytes.extend(self.ticks.to_le_bytes());
        for number in [
            self.music,
            self.event_music,
            self.change,
            self.track_count,
            self.pending,
            self.playing,
            self.mood,
            self.mood_before,
        ] {
            bytes.extend(number.to_le_bytes());
        }
        bytes
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        game.random.state = self.random;
        game.header.0[WOODCUTS_SEEN_OFFSET - 1] = self.byte_before;
        game.header.0[WOODCUTS_SEEN_OFFSET..WOODCUTS_SEEN_OFFSET + 2]
            .copy_from_slice(&self.shown.to_le_bytes());
        game.background_music_on = self.music;
        game.event_music_on = self.event_music;
        game.sound_effects_on = 0;
        game.music_change = self.change;
        game.is_game_disc_in_drive = true;
        game.is_other_disc_in_drive = false;
        game.pending_tune = self.pending;
        game.current_tune = self.playing;
        game.mood = self.mood;
        game.next_mood = 0;
        game.previous_mood = self.mood_before;
        game
    }
}

struct ClockReporting {
    ticks: i32,
}

impl TickClock for ClockReporting {
    fn ticks(&mut self) -> i32 {
        self.ticks
    }
}

/// Every woodcut from nought to sixteen, each with none of the woodcuts shown, all of
/// them, only itself and all but itself, and the byte before the notes clear and with the
/// bit a woodcut numbered nought would have; tunes and the music of events each switched on
/// and off; with and without a change of tune asked for; the game's disc and another of
/// five tracks; no tune asked for and one; the tune playing being none and the tune of the
/// meeting with the natives; and the mood before being the mood of the new world and
/// another. The clock and the generator differ from case to case.
///
/// Left out: woodcuts below nought, which woodcut_show refuses.
fn woodcut_cases() -> Vec<WoodcutCase> {
    const LAST_WOODCUT: i16 = 16;
    const SWITCHES: [(i16, i16); 4] = [(0, 0), (0, 1), (1, 0), (1, 1)];
    const STEP: u32 = 0x9e37_79b9;

    let mut cases = Vec::new();
    let mut case_number: u32 = 0;
    for index in 0..=LAST_WOODCUT {
        let own_bit = if index > 0 { 1u16 << (index - 1) } else { 0 };
        for shown in [0, u16::MAX, own_bit, !own_bit] {
            for (music, event_music) in SWITCHES {
                for playing in [0, 0x33] {
                    for mood_before in [2, 5] {
                        case_number += 1;
                        cases.push(WoodcutCase {
                            index,
                            byte_before: if (case_number / 2).is_multiple_of(2) {
                                0
                            } else {
                                0x80
                            },
                            shown,
                            random: case_number.wrapping_mul(STEP),
                            ticks: (case_number.wrapping_mul(STEP) >> 9) as i32,
                            music,
                            event_music,
                            change: (case_number % 2) as i16,
                            track_count: if case_number.is_multiple_of(3) { 5 } else { 27 },
                            pending: if case_number.is_multiple_of(5) {
                                0x2b
                            } else {
                                -1
                            },
                            playing,
                            mood: 1,
                            mood_before,
                        });
                    }
                }
            }
        }
    }
    cases
}

#[test]
fn woodcut_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in woodcut_cases() {
        oracle_input.extend(case.oracle_input());
        let mut game = case.game();
        let mut system = noting_system(WOODCUT_TASKS);
        system.pair = (640, 480);
        system.picture_widths = Some(woodcut_picture_width);
        system.disc.track_count = case.track_count;
        let mut clock = ClockReporting { ticks: case.ticks };
        woodcut(
            &mut game,
            &mut system,
            &mut clock,
            &Controls::default(),
            case.index,
        );
        let (tracks_played, last_track) = take_tracks_played(&mut system);
        ported_results.extend(&game.header.0[WOODCUTS_SEEN_OFFSET - 1..WOODCUTS_SEEN_OFFSET + 2]);
        for number in [
            game.music_change,
            i16::from(game.is_game_disc_in_drive),
            i16::from(game.is_other_disc_in_drive),
            game.pending_tune,
            game.current_tune,
            game.mood,
            game.previous_mood,
            system.disc.player_calls,
            tracks_played,
            last_track,
        ] {
            ported_results.extend(number.to_le_bytes());
        }
        ported_results.extend(game.random.state.to_le_bytes());
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original("woodcut", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "woodcut_show reads no line for woodcut -1")]
fn woodcut_refuses_a_woodcut_below_nought() {
    let mut game = Game::blank();
    let mut system = noting_system(WOODCUT_TASKS);
    let mut clock = ClockReporting { ticks: 0 };
    woodcut(&mut game, &mut system, &mut clock, &Controls::default(), -1);
}

/// Matches the runner of show_fathers in `oracle/groups/window_system.c`.
fn father_portrait_width(resource: i16) -> i16 {
    20 + resource % 7
}

fn father_portrait_height(resource: i16) -> i16 {
    30 + resource % 5
}

fn seats_of_the_runner(fathers: [u8; FATHER_COUNT]) -> FatherSeats {
    FatherSeats {
        fathers,
        lefts: std::array::from_fn(|seat| 24 * seat as i16),
        tops: std::array::from_fn(|seat| 40 + 12 * seat as i16),
    }
}

/// Matches `oracle/groups/window_system.c`.
const SIZED_PORT_ROWS: FarPointer = FarPointer(0x1060_3700);
const MADE_PORT_ROWS: FarPointer = FarPointer(0x1060_3800);
const NATION_FATHER_BITS_OFFSET: usize = 7;
const FATHER_NOTE_BYTES: usize = 4;

/// A case of show_fathers, as `oracle/groups/window_system.c` reads it.
struct FathersCase {
    nation: i16,
    new_father: i16,
    fathers_noted: [u8; FATHER_NOTE_BYTES],
    seated: [u8; FATHER_COUNT],
    answer: u32,
    random: u32,
}

impl FathersCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(self.nation.to_le_bytes());
        bytes.extend(self.new_father.to_le_bytes());
        bytes.extend(self.fathers_noted);
        bytes.extend(self.seated);
        bytes.extend(self.answer.to_le_bytes());
        bytes.extend(self.random.to_le_bytes());
        bytes
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        game.random.state = self.random;
        game.nations[self.nation as usize].0[NATION_FATHER_BITS_OFFSET..][..FATHER_NOTE_BYTES]
            .copy_from_slice(&self.fathers_noted);
        game.father_seats = seats_of_the_runner(self.seated);
        game
    }

    fn system(&self) -> NotingSystem {
        let mut system = noting_system(self.answer);
        system.pair = (640, 480);
        system.picture_widths = Some(father_portrait_width);
        system.picture_heights = Some(father_portrait_height);
        system.made_ports_get_rows = true;
        system
    }
}

/// Every nation; the seats in order, reversed, with fathers seated twice and with fathers
/// past the last; no new father, as -1 and as -2, and the fathers of the first, the middle
/// and the last seat as the new one; the nation having no father, every father, every other
/// one and only the new one; the wait ended after one task and after two.
///
/// Left out: a nation past the European powers, whose notes the original would read and
/// change past the nations' records.
fn fathers_cases() -> Vec<FathersCase> {
    const STEP: u32 = 0x9e37_79b9;
    let in_order: [u8; FATHER_COUNT] = std::array::from_fn(|seat| seat as u8);
    let reversed: [u8; FATHER_COUNT] = std::array::from_fn(|seat| (FATHER_COUNT - 1 - seat) as u8);
    let seated_twice: [u8; FATHER_COUNT] = std::array::from_fn(|seat| (seat % 13) as u8);
    let some_past_the_last: [u8; FATHER_COUNT] = std::array::from_fn(|seat| {
        if seat % 5 == 4 {
            (FATHER_COUNT + seat / 5) as u8
        } else {
            seat as u8
        }
    });

    let mut cases = Vec::new();
    let mut case_number: u32 = 0;
    for nation in 0..4i16 {
        for seated in [in_order, reversed, seated_twice, some_past_the_last] {
            let fathers_seated = [seated[0], seated[12], seated[24]].map(i16::from);
            for new_father in [-1, -2].into_iter().chain(fathers_seated) {
                let own_note = if new_father >= 0 {
                    1u32 << new_father
                } else {
                    0
                };
                for fathers_noted in [0, u32::MAX, 0x5555_5555, own_note] {
                    case_number += 1;
                    cases.push(FathersCase {
                        nation,
                        new_father,
                        fathers_noted: fathers_noted.to_le_bytes(),
                        seated,
                        answer: 1 + case_number % 2,
                        random: case_number.wrapping_mul(STEP),
                    });
                }
            }
        }
    }
    cases
}

#[test]
fn show_fathers_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in fathers_cases() {
        oracle_input.extend(case.oracle_input());
        let mut game = case.game();
        let mut system = case.system();
        show_fathers(
            &mut game,
            &mut system,
            &Controls::default(),
            case.nation,
            case.new_father,
        );
        ported_results.extend(
            &game.nations[case.nation as usize].0[NATION_FATHER_BITS_OFFSET..][..FATHER_NOTE_BYTES],
        );
        ported_results.extend(game.random.state.to_le_bytes());
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original("show_fathers", &oracle_input, &ported_results);
}

/// The cases of show_fathers, the nation's being the one the report is about; the case's new
/// father is not read.
#[test]
fn show_floor_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in fathers_cases() {
        oracle_input.extend(case.oracle_input());
        let mut game = case.game();
        game.congress_nation = case.nation;
        let mut system = case.system();
        show_floor(&mut game, &mut system, &Controls::default());
        ported_results.extend(
            &game.nations[case.nation as usize].0[NATION_FATHER_BITS_OFFSET..][..FATHER_NOTE_BYTES],
        );
        ported_results.extend(game.random.state.to_le_bytes());
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original("ShowFloor", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "show_fathers has no seat to bring father 25 into")]
fn show_fathers_refuses_a_new_father_with_no_seat() {
    let case = FathersCase {
        nation: 0,
        new_father: 25,
        fathers_noted: [0; FATHER_NOTE_BYTES],
        seated: std::array::from_fn(|seat| seat as u8),
        answer: 1,
        random: 0,
    };
    let mut game = case.game();
    show_fathers(&mut game, &mut case.system(), &Controls::default(), 0, 25);
}

/// Matches the runner of declaration_of_independence in `oracle/groups/window_system.c`.
fn signing_picture_width(resource: i16) -> i16 {
    (4 + i32::from(resource) * 7 % 29) as i16
}

fn signing_picture_height(_: i16) -> i16 {
    12
}

const LEADER_NAMES_BYTES: usize = 4 * NATION_TEXT_RECORD_BYTES;

/// A case of declaration_of_independence, as `oracle/groups/window_system.c` reads it.
#[derive(Clone, Copy)]
struct SigningCase {
    player: i16,
    names: [u8; LEADER_NAMES_BYTES],
    answer: u32,
    first_call: i16,
}

impl SigningCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = self.player.to_le_bytes().to_vec();
        bytes.extend(self.names);
        bytes.extend(self.answer.to_le_bytes());
        bytes.extend(self.first_call.to_le_bytes());
        bytes
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        write_i16(&mut game.header.0, HEADER_PLAYER_NATION_OFFSET, self.player);
        for (record, bytes) in game
            .nation_texts
            .iter_mut()
            .zip(self.names.chunks(NATION_TEXT_RECORD_BYTES))
        {
            record.0.copy_from_slice(bytes);
        }
        game
    }

    fn system(&self) -> NotingSystem {
        let mut system = noting_system(self.answer);
        system.pair = (640, 480);
        system.picture_widths = Some(signing_picture_width);
        system.picture_heights = Some(signing_picture_height);
        system
    }

    /// Signs the name and gives the stretch of calls from the case's first noted call on.
    fn ported_calls(&self) -> NotingSystem {
        let mut game = self.game();
        let mut system = self.system();
        declaration_of_independence(&mut game, &mut system, &Controls::default());
        let first_call = (self.first_call as usize).min(system.calls.len());
        system.calls.drain(..first_call);
        system.calls.truncate(NOTED_CALLS);
        system
    }
}

/// The leader names' table with `name` as the player's, its other bytes filled from
/// `filler`, a zero byte now and then among them.
fn leader_names_with(
    dice: &mut Dice,
    player: i16,
    name: &[u8],
    filler: &[u8],
) -> [u8; LEADER_NAMES_BYTES] {
    let mut names: [u8; LEADER_NAMES_BYTES] = std::array::from_fn(|_| {
        if dice.one_in(9) {
            0
        } else {
            filler[dice.roll(filler.len() as u32) as usize]
        }
    });
    let start = player as usize * NATION_TEXT_RECORD_BYTES;
    names[start..][..name.len()].copy_from_slice(name);
    names[start + name.len()] = 0;
    names
}

/// A name of `length` characters drawn from `characters`.
fn name_from(dice: &mut Dice, characters: &[u8], length: usize) -> Vec<u8> {
    (0..length)
        .map(|_| characters[dice.roll(characters.len() as u32) as usize])
        .collect()
}

/// Every player; no name, a usual one, one starting with a space, one with the byte that
/// reads as the end of input, each capital and each small letter; names of letters, and of
/// letters with spaces and other characters, from one character to the longest the buffer
/// holds, which reach the last letter's edge and the end of the line at every width; names
/// running on into the next record; the wait ended after one task and after two. Each case
/// is compared a stretch of calls at a time.
///
/// Left out: characters from 0x80 to 0xfe, whose class the original reads from before its
/// class table.
#[test]
fn declaration_of_independence_matches_the_original() {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    const MIXED: &[u8] = b"Ab cDe.fG h-Ij'Kl,mNo pQrS tUv0wX9yZ \xff";
    const FILLER: &[u8] = b"Ab c.\xff";

    let mut dice = Dice(0xd0c1);
    let mut names: Vec<(i16, Vec<u8>)> = vec![
        (0, Vec::new()),
        (1, b"Peter Minuit".to_vec()),
        (2, b" Hernan Cortes".to_vec()),
        (3, b"A\xffb".to_vec()),
    ];
    for letter in 0..26u8 {
        let capital = b'A' + letter;
        let small = b'a' + letter;
        names.push((i16::from(letter % 4), vec![capital, small, b'.']));
    }
    for length in [1, 2, 5, 9, 13, 17, 21, 26, 34, 47, 51, 60, 79] {
        for characters in [LETTERS, MIXED] {
            let player = if length < NATION_TEXT_RECORD_BYTES {
                dice.roll(4) as i16
            } else {
                dice.roll(3) as i16
            };
            names.push((player, name_from(&mut dice, characters, length)));
        }
    }

    let mut cases = Vec::new();
    for (case_number, (player, name)) in names.iter().enumerate() {
        let mut case = SigningCase {
            player: *player,
            names: leader_names_with(&mut dice, *player, name, FILLER),
            answer: 1 + case_number as u32 % 2,
            first_call: 0,
        };
        let mut game = case.game();
        let mut system = case.system();
        declaration_of_independence(&mut game, &mut system, &Controls::default());
        let calls_made = system.calls.len();
        for first_call in (0..=calls_made).step_by(NOTED_CALLS) {
            case.first_call = first_call as i16;
            cases.push(case);
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in &cases {
        oracle_input.extend(case.oracle_input());
        extend_with_calls(&mut ported_results, &case.ported_calls());
    }
    assert_matches_original(
        "declaration_of_independence",
        &oracle_input,
        &ported_results,
    );
}

/// Matches the runner of show_ship in `oracle/groups/window_system.c`.
const SHIP_HEADER_DIFFICULTY_OFFSET: usize = 38;
const SHIP_DIFFICULTY_WORDS: i16 = 30;
const SHIP_HOME_PORTS: i16 = 40;
const SHIP_COUNTRIES: i16 = 50;

/// The opening's player, the windows it opens over, and the game's random numbers, as the
/// runners of show_ship and build_check in `oracle/groups/window_system.c` read them.
#[derive(Clone, Copy)]
struct OpeningGiven {
    nation: i16,
    difficulty: u8,
    has_backdrop: bool,
    main_window: u32,
    backdrop_window: u32,
    random: u32,
    first_call: i16,
}

impl OpeningGiven {
    fn of_variant(variant: usize, nation: i16) -> OpeningGiven {
        OpeningGiven {
            nation,
            difficulty: (variant % 5) as u8,
            has_backdrop: variant.is_multiple_of(2),
            main_window: cycled(&WINDOWS, variant),
            backdrop_window: cycled(&WINDOWS, variant + 1),
            random: (variant as u32).wrapping_mul(0x9e37_79b9),
            first_call: 0,
        }
    }

    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = self.nation.to_le_bytes().to_vec();
        bytes.push(self.difficulty);
        bytes.push(u8::from(self.has_backdrop));
        for number in [self.main_window, self.backdrop_window, self.random] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.extend(self.first_call.to_le_bytes());
        bytes
    }

    fn game(&self) -> Game {
        let mut game = DrawnCase::PLAIN.game();
        for (level, word) in game.difficulty_words.iter_mut().enumerate() {
            *word = SHIP_DIFFICULTY_WORDS + level as i16;
        }
        for nation in 0..4 {
            game.data_words.home_ports[nation] = SHIP_HOME_PORTS + nation as i16;
            game.nation_names[nation] = SHIP_COUNTRIES + nation as i16;
            let leader = &mut game.nation_texts[nation].0;
            leader.fill(0);
            leader[..7].copy_from_slice(b"Leader\0");
            leader[6] = b'A' + nation as u8;
        }
        write_i16(&mut game.header.0, HEADER_PLAYER_NATION_OFFSET, self.nation);
        game.header.0[SHIP_HEADER_DIFFICULTY_OFFSET] = self.difficulty;
        game.random.state = self.random;
        game.main_window = Screen {
            window: WindowRef(self.main_window),
            ..Screen::default()
        };
        if self.has_backdrop {
            game.backdrop_window = BACKDROP_OBJECT;
            game.backdrop = Some(EventWindowParts {
                screen: Screen {
                    window: WindowRef(self.backdrop_window),
                    ..Screen::default()
                },
                table: EventTable::EMPTY,
                events: EventWindow::NOT_RUNNING,
            });
        }
        game
    }

    fn system(&self) -> NotingSystem {
        let mut system = noting_system(0);
        system.pair = (640, 480);
        system.made_ports_get_rows = true;
        system
    }

    /// What the runners answer after the routine, from the case's first noted call on.
    fn ported_answer(&self, game: &Game, mut system: NotingSystem) -> Vec<u8> {
        let mut answer = game.random.state.to_le_bytes().to_vec();
        answer.extend(opening_dismissals(game).to_le_bytes());
        let first_call = (self.first_call as usize).min(system.calls.len());
        system.calls.drain(..first_call);
        system.calls.truncate(NOTED_CALLS);
        extend_with_calls(&mut answer, &system);
        answer
    }
}

/// Makes a case for each stretch of calls its routine makes, the first call noted being
/// what `with_first_call` sets.
fn in_stretches<Case: Copy>(
    case: Case,
    calls_made: usize,
    with_first_call: impl Fn(&mut Case, i16),
) -> Vec<Case> {
    (0..=calls_made)
        .step_by(NOTED_CALLS)
        .map(|first_call| {
            let mut stretch = case;
            with_first_call(&mut stretch, first_call as i16);
            stretch
        })
        .collect()
}

/// A case of show_ship, as `oracle/groups/window_system.c` reads it.
#[derive(Clone, Copy)]
struct ShipCase {
    pages: [i16; 2],
    opening: OpeningGiven,
}

impl ShipCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes: Vec<u8> = self
            .pages
            .iter()
            .flat_map(|page| page.to_le_bytes())
            .collect();
        bytes.extend(self.opening.oracle_input());
        bytes
    }

    /// Shows the two pages and gives the game and the system afterwards.
    fn shown(&self) -> (Game, NotingSystem) {
        let mut game = self.opening.game();
        let mut system = self.opening.system();
        for page in self.pages {
            show_ship(&mut game, &mut system, &Controls::default(), page);
        }
        (game, system)
    }

    fn ported_answer(&self) -> Vec<u8> {
        let (game, system) = self.shown();
        self.opening.ported_answer(&game, system)
    }
}

/// A case of build_check, as `oracle/groups/window_system.c` reads it.
#[derive(Clone, Copy)]
struct CheckCase {
    flag: i16,
    sent_away: bool,
    over: bool,
    next_page: i16,
    last_shown: i32,
    first_ticks: i32,
    step: i16,
    checks: i16,
    opening: OpeningGiven,
}

impl CheckCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for number in [
            self.flag,
            i16::from(self.sent_away),
            i16::from(self.over),
            self.next_page,
        ] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.extend(self.last_shown.to_le_bytes());
        bytes.extend(self.first_ticks.to_le_bytes());
        bytes.extend(self.step.to_le_bytes());
        bytes.extend(self.checks.to_le_bytes());
        bytes.extend(self.opening.oracle_input());
        bytes
    }

    /// The clock at the check numbered `check`, which the system also answers with.
    fn ticks_at(&self, check: i16) -> i32 {
        self.first_ticks + i32::from(check) * i32::from(self.step)
    }

    /// Makes the checks and gives the answer of each, a bit each from the lowest, with the
    /// game and the system afterwards.
    fn checked(&self) -> (u16, Game, NotingSystem) {
        let mut game = self.opening.game();
        game.is_opening_dismissed = self.sent_away;
        game.are_opening_pages_over = self.over;
        game.next_opening_page = self.next_page;
        game.opening_page_shown_at = self.last_shown;
        let mut system = self.opening.system();
        let mut answers = 0u16;
        for check in 0..self.checks {
            system.answer = self.ticks_at(check) as u32;
            let answer = build_check(&mut game, &mut system, &Controls::default(), self.flag);
            answers |= (answer as u16) << check;
        }
        (answers, game, system)
    }

    fn ported_answer(&self) -> Vec<u8> {
        let (answers, game, system) = self.checked();
        let mut answer = answers.to_le_bytes().to_vec();
        for number in [
            i16::from(game.are_opening_pages_over),
            game.next_opening_page,
        ] {
            answer.extend(number.to_le_bytes());
        }
        answer.extend(game.opening_page_shown_at.to_le_bytes());
        answer.extend(self.opening.ported_answer(&game, system));
        answer
    }
}

/// Which handlers send the opening away, as the runner of show_ship gives them.
fn opening_dismissals(game: &Game) -> i16 {
    let opening = &game.opening_window.table.handlers;
    let mut dismissals = i16::from(opening[Event::KeyDown as usize] == OPENING_DISMISS_1040_7D80)
        | i16::from(opening[Event::LeftButtonDown as usize] == OPENING_DISMISS_1040_7D94) << 1;
    if let Some(backdrop) = &game.backdrop {
        let backdrop = &backdrop.table.handlers;
        dismissals |= i16::from(backdrop[Event::LeftClick as usize] == OPENING_DISMISS_1040_7D94)
            << 2
            | i16::from(backdrop[Event::RightClick as usize] == OPENING_DISMISS_1040_7D94) << 3
            | i16::from(backdrop[Event::KeyDownAfter as usize] == OPENING_DISMISS_1040_7D80) << 4;
    }
    dismissals
}

/// The first page and then each page from one below the first to one past the last, with
/// no text served for those two; each page twice, as a later page shown without the first
/// before it; every European power, the Dutch and the others named apart; every difficulty
/// level; over the main window and over a backdrop. Each case is compared a stretch of
/// calls at a time.
///
/// Left out: a nation past the European powers and a difficulty past the last, whose words
/// the original would read from beside their tables.
#[test]
fn show_ship_matches_the_original() {
    let mut cases = Vec::new();
    let mut variant = 0;
    let page_pairs = (-1..=10)
        .map(|page| [0, page])
        .chain((1..=6).map(|page| [page, page]));
    for pages in page_pairs {
        for nation in 0..4 {
            variant += 1;
            let case = ShipCase {
                pages,
                opening: OpeningGiven::of_variant(variant, nation),
            };
            let calls_made = case.shown().1.calls.len();
            cases.extend(in_stretches(case, calls_made, |case, first_call| {
                case.opening.first_call = first_call;
            }));
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in &cases {
        oracle_input.extend(case.oracle_input());
        ported_results.extend(case.ported_answer());
    }
    assert_matches_original("show_ship", &oracle_input, &ported_results);
}

/// Matches the runner of bloop in `oracle/groups/window_system.c`.
const SITES_BYTES: usize = 4176;
const SITES_PATTERN_SALT: usize = 91;

/// A game whose sites plane holds the pattern's bytes, on a map of `map_size`, and whose
/// opening's pages are not due.
fn game_with_patterned_sites(map_size: MapSize, is_opening_sent_away: bool) -> Game {
    let mut game = Game::blank();
    game.is_opening_dismissed = is_opening_sent_away;
    game.map.sites = (0..SITES_BYTES)
        .map(|position| pattern_byte(position, SITES_PATTERN_SALT))
        .collect();
    game.map_size = map_size;
    game
}

fn sites_and_calls(game: &Game, system: &NotingSystem) -> Vec<u8> {
    let mut answer = game.map.sites.clone();
    extend_with_calls(&mut answer, system);
    answer
}

/// Squares off the map on each side, at its first and last column and row and just inside
/// them, and in the middle, on a map as large as the plane and a smaller one; the opening
/// sent away by the player or not.
#[test]
fn bloop_matches_the_original() {
    const MAP_SIZES: [MapSize; 2] = [
        MapSize {
            width: 58,
            height: 72,
        },
        MapSize {
            width: 40,
            height: 30,
        },
    ];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for map_size in MAP_SIZES {
        let (width, height) = (map_size.width, map_size.height);
        for x in [-1, 0, 1, 2, 20, width - 2, width - 1, width] {
            for y in [-1, 0, 1, 2, 14, height - 2, height - 1, height] {
                let is_sent_away = (x + y) % 3 == 0;
                for number in [width, height, x, y, i16::from(is_sent_away)] {
                    oracle_input.extend(number.to_le_bytes());
                }
                let mut game = game_with_patterned_sites(map_size, is_sent_away);
                let mut system = noting_system(0);
                bloop(&mut game, &mut system, &Controls::default(), x, y);
                ported_results.extend(sites_and_calls(&game, &system));
            }
        }
    }
    assert_matches_original("bloop", &oracle_input, &ported_results);
}

/// A brush that walks from a square of a map.
type Brush = fn(&mut Game, &mut NotingSystem, &Controls, i16, i16);

/// The brush bounds the map is made with, with and without a margin north and south; bounds
/// that hold one square; bounds with an edge past what a signed byte holds, so that the
/// east edge is below the west, or the west edge below the map. From the middle of the map, near each corner of the bounds,
/// and on the west edge; generators seeded at each end of their range and between; the
/// opening sent away or not.
fn assert_brush_matches_the_original(routine: &str, brush: Brush) {
    const MAP_SIZES: [MapSize; 2] = [
        MapSize {
            width: 58,
            height: 72,
        },
        MapSize {
            width: 40,
            height: 30,
        },
    ];
    const SEEDS: [u16; 5] = [0, 1, 12345, 0x7fff, 0xffff];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for map_size in MAP_SIZES {
        let (width, height) = (map_size.width, map_size.height);
        let all_bounds: [[i16; 4]; 5] = [
            [3, width - 6, 0, height],
            [3, width - 6, 5, height - 6],
            [19, 21, 9, 11],
            [3, 200, -1, height],
            [200, width - 6, 0, height],
        ];
        for [west, east, north, south] in all_bounds {
            let starts = [
                (width / 2, height / 2),
                (4, 6),
                (width - 7, height - 7),
                (west, height / 2),
                (20, 10),
            ];
            for (x, y) in starts {
                for seed in SEEDS {
                    let is_sent_away = seed % 2 == 1;
                    let numbers = [
                        width,
                        height,
                        x,
                        y,
                        i16::from(is_sent_away),
                        west,
                        east,
                        north,
                        south,
                        seed as i16,
                    ];
                    for number in numbers {
                        oracle_input.extend(number.to_le_bytes());
                    }
                    let mut game = game_with_patterned_sites(map_size, is_sent_away);
                    game.steps.column_steps = COMPASS_COLUMN_STEPS;
                    game.steps.row_steps = COMPASS_ROW_STEPS;
                    game.brush_bounds = BrushBounds {
                        west: west as i8,
                        east: east as i8,
                        north: north as i8,
                        south: south as i8,
                    };
                    game.random = RandomGenerator::seeded_with(seed);
                    let mut system = noting_system(0);
                    brush(&mut game, &mut system, &Controls::default(), x, y);
                    ported_results.extend(sites_and_calls(&game, &system));
                    ported_results.extend(game.random.state.to_le_bytes());
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn island_matches_the_original() {
    assert_brush_matches_the_original("island", island);
}

#[test]
fn blob_matches_the_original() {
    assert_brush_matches_the_original("blob", blob);
}

#[test]
fn blob2_matches_the_original() {
    assert_brush_matches_the_original("blob2", blob2);
}

const RING_COLUMN_STEPS: [i8; 21] = [
    0, 1, 1, 1, 0, -1, -1, -1, 0, 2, 2, 2, 0, -2, -2, -2, -1, 1, 1, -1, 0,
];
const RING_ROW_STEPS: [i8; 21] = [
    -1, -1, 0, 1, 1, 1, 0, -1, -2, -1, 0, 1, 2, 1, 0, -1, -2, -2, 2, 2, 0,
];
const TERRAIN_PATTERN_SALT: usize = 37;
const OCEAN_BYTE: u8 = 25;
const HIGH_GROUND_BIT: u8 = 0x20;
const RIVER_BIT: u8 = 0x40;
const MOUNTAINS_BIT: u8 = 0x80;
const FIRST_OPEN_LAND: u8 = 2;

/// A map of a land in an ocean, or of land to its edges, its kinds of land, hills,
/// mountains and rivers drawn from the pattern; the bytes past the map hold the pattern itself.
fn land_in_an_ocean(map_size: MapSize, is_land_to_the_edges: bool) -> Vec<u8> {
    let (width, height) = (i32::from(map_size.width), i32::from(map_size.height));
    let mut terrain: Vec<u8> = (0..SITES_BYTES)
        .map(|position| pattern_byte(position, TERRAIN_PATTERN_SALT))
        .collect();
    for y in 0..height {
        for x in 0..width {
            let position = (y * width + x) as usize;
            let across = (2 * x - width) * height;
            let down = (2 * y - height) * width;
            let is_land = is_land_to_the_edges
                || across * across + down * down < (width * height * 7 / 10).pow(2);
            let seed = terrain[position];
            terrain[position] = if !is_land {
                OCEAN_BYTE
            } else if seed.is_multiple_of(14) {
                (seed % 24) | HIGH_GROUND_BIT | MOUNTAINS_BIT
            } else if seed.is_multiple_of(7) {
                (seed % 24) | HIGH_GROUND_BIT
            } else if seed.is_multiple_of(23) {
                (seed % 16) | RIVER_BIT
            } else if seed.is_multiple_of(11) {
                16 + seed % 9
            } else {
                seed % 16
            };
        }
    }
    terrain
}

/// Every land mass and climate the game draws, from none to 3, with the two other options
/// set; seeds at each end of their range and between; two map sizes, each with a land in
/// an ocean and with land to its edges; the planes' bytes in use as many as the map has,
/// and fewer. A count of bytes past 16 bits is left out: the oracle's copy takes all 32 of
/// them.
#[test]
fn do_rivers_matches_the_original() {
    const MAP_SIZES: [MapSize; 2] = [
        MapSize {
            width: 58,
            height: 72,
        },
        MapSize {
            width: 40,
            height: 30,
        },
    ];
    const SEEDS: [u16; 3] = [1, 12345, 0xffff];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let maps = MAP_SIZES
        .into_iter()
        .flat_map(|map_size| [(map_size, false), (map_size, true)]);
    for (map_size, is_land_to_the_edges) in maps {
        let terrain = land_in_an_ocean(map_size, is_land_to_the_edges);
        let squares = (map_size.width * map_size.height) as u16;
        for map_bytes in [squares, squares / 2] {
            for land_mass in 0..=3 {
                for climate in 0..=3 {
                    for seed in SEEDS {
                        let world_options = [land_mass, 2 - land_mass % 3, 1, climate];
                        let is_sent_away = seed % 2 == 1;
                        let numbers = [
                            map_size.width,
                            map_size.height,
                            map_bytes as i16,
                            world_options[0],
                            world_options[1],
                            world_options[2],
                            world_options[3],
                            seed as i16,
                            i16::from(is_sent_away),
                        ];
                        for number in numbers {
                            oracle_input.extend(number.to_le_bytes());
                        }
                        oracle_input.extend(&terrain);
                        let mut game = game_with_patterned_sites(map_size, is_sent_away);
                        game.map.terrain = terrain.clone();
                        game.map_bytes = u32::from(map_bytes);
                        game.steps.column_steps = COMPASS_COLUMN_STEPS;
                        game.steps.row_steps = COMPASS_ROW_STEPS;
                        game.steps.side_column_steps = SIDE_COLUMN_STEPS;
                        game.steps.side_row_steps = SIDE_ROW_STEPS;
                        game.steps.field_column_steps = RING_COLUMN_STEPS;
                        game.steps.field_row_steps = RING_ROW_STEPS;
                        game.world_options = world_options;
                        game.random = RandomGenerator::seeded_with(seed);
                        let mut system = noting_system(0);
                        do_rivers(&mut game, &mut system, &Controls::default());
                        ported_results.extend(&game.map.terrain);
                        ported_results.extend(sites_and_calls(&game, &system));
                        ported_results.extend(game.random.state.to_le_bytes());
                    }
                }
            }
        }
    }
    assert_matches_original("do_rivers", &oracle_input, &ported_results);
}

const FEATURES_PATTERN_SALT: usize = 53;
const CONTINENTS_PATTERN_SALT: usize = 59;
const TERRAIN_TABLE_PATTERN_SALT: usize = 61;
const OPEN_SEA_REGION: u8 = 1;
const TERRAIN_VALUE_OFFSET: usize = 5;
const SCENERY_SEEDS: [i16; 3] = [0, 1, 0x2b5d];

/// A plane of the pattern's bytes.
fn patterned_plane(salt: usize) -> Vec<u8> {
    (0..SITES_BYTES)
        .map(|position| pattern_byte(position, salt))
        .collect()
}

/// Continents of the pattern, where ocean squares are mostly of the open sea.
fn continents_of(terrain: &[u8]) -> Vec<u8> {
    let mut continents = patterned_plane(CONTINENTS_PATTERN_SALT);
    for (continent, terrain_byte) in continents.iter_mut().zip(terrain) {
        let is_open_sea = *terrain_byte == OCEAN_BYTE && *continent % 3 != 0;
        if is_open_sea {
            *continent = (*continent & 0xf0) | OPEN_SEA_REGION;
        }
    }
    continents
}

/// Two map sizes each with a land in an ocean and with land to its edges; features,
/// continents, sites and the terrain table of the pattern, but for values as small as the
/// game's, so that scores spread over their range, or large enough to reach the highest;
/// no scenery seed, so no
/// resources, and two that place them; each kind of terrain with a resource of its own, or
/// none so that the kind's own stands in.
#[test]
fn map_analysis_matches_the_original() {
    const MAP_SIZES: [MapSize; 2] = [
        MapSize {
            width: 58,
            height: 72,
        },
        MapSize {
            width: 40,
            height: 30,
        },
    ];
    let resource_values: [u8; 14] = std::array::from_fn(|resource| (resource * 3 % 7) as u8);
    let features = patterned_plane(FEATURES_PATTERN_SALT);
    let sites = patterned_plane(SITES_PATTERN_SALT);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let maps = MAP_SIZES
        .into_iter()
        .flat_map(|map_size| [(map_size, false), (map_size, true)]);
    for (map_size, is_land_to_the_edges) in maps {
        let terrain = land_in_an_ocean(map_size, is_land_to_the_edges);
        let continents = continents_of(&terrain);
        let cases = SCENERY_SEEDS
            .into_iter()
            .enumerate()
            .flat_map(|(variant, seed)| [(variant, seed, 4), (variant, seed, 12)]);
        for (variant, scenery_seed, value_kinds) in cases {
            let mut terrain_table = patterned_plane(TERRAIN_TABLE_PATTERN_SALT)[..29 * 16].to_vec();
            for (kind, row) in terrain_table.chunks_mut(16).enumerate() {
                row[TERRAIN_VALUE_OFFSET] = (kind % value_kinds) as u8;
            }
            let terrain_resources: [i16; 32] =
                std::array::from_fn(|kind| ((kind + variant) % 15) as i16 % 14);
            let is_sent_away = variant == 1;
            for number in [
                map_size.width,
                map_size.height,
                scenery_seed,
                i16::from(is_sent_away),
            ]
            .into_iter()
            .chain(terrain_resources)
            {
                oracle_input.extend(number.to_le_bytes());
            }
            oracle_input.extend(resource_values);
            oracle_input.extend(&terrain_table);
            for plane in [&terrain, &features, &continents, &sites] {
                oracle_input.extend(plane);
            }
            let mut game = game_with_patterned_sites(map_size, is_sent_away);
            game.map.terrain = terrain.clone();
            game.map.features = features.clone();
            game.map.continents = continents.clone();
            game.steps.column_steps = COMPASS_COLUMN_STEPS;
            game.steps.row_steps = COMPASS_ROW_STEPS;
            game.steps.field_column_steps = RING_COLUMN_STEPS;
            game.steps.field_row_steps = RING_ROW_STEPS;
            game.scenery_seed = scenery_seed;
            game.terrain_bonuses = terrain_resources;
            game.data_tables.resource_values = resource_values;
            for (facts, bytes) in game.terrain_facts.iter_mut().zip(terrain_table.chunks(16)) {
                facts.0.copy_from_slice(bytes);
            }
            let mut system = noting_system(0);
            map_analysis(&mut game, &mut system, &Controls::default());
            ported_results.extend(sites_and_calls(&game, &system));
            ported_results.extend(game.ocean_x.to_le_bytes());
            ported_results.extend(game.ocean_y.to_le_bytes());
        }
    }
    assert_matches_original("map_analysis", &oracle_input, &ported_results);
}

/// Islands of one square at every other column of every other row, more than the site
/// plane's bytes can number, in an ocean.
fn scattered_islands(map_size: MapSize) -> Vec<u8> {
    let mut terrain = land_in_an_ocean(map_size, true);
    let width = map_size.width as usize;
    for (position, terrain_byte) in terrain.iter_mut().enumerate() {
        let (x, y) = (position % width, position / width);
        if x % 2 == 1 || y % 2 == 1 {
            *terrain_byte = OCEAN_BYTE;
        }
    }
    terrain
}

/// A map of land where `is_land` says, and ocean elsewhere.
fn map_drawn_by(map_size: MapSize, is_land: impl Fn(usize, usize) -> bool) -> Vec<u8> {
    let width = map_size.width as usize;
    (0..SITES_BYTES)
        .map(|position| {
            let (x, y) = (position % width, position / width);
            if is_land(x, y) {
                FIRST_OPEN_LAND
            } else {
                OCEAN_BYTE
            }
        })
        .collect()
}

/// Two arms of a U, whose regions are the first two numbered and join three rows on, and
/// thirteen islands beside them numbered from 3 to 15: the second number is left free.
fn joined_arms_beside_islands(x: usize, y: usize) -> bool {
    let is_arm = (x == 56 || x == 54) && (3..=5).contains(&y);
    let is_foot = (54..=56).contains(&x) && y == 5;
    let is_island = y == 3 && (28..=52).contains(&x) && x.is_multiple_of(2);
    is_arm || is_foot || is_island
}

/// Land with lakes too many to number at every third column of every third row, kept off
/// the first and last rows inside the border so that the land is numbered in full.
fn lakes_off_the_poles(map_size: MapSize) -> impl Fn(usize, usize) -> bool {
    let last_land_row = map_size.height as usize - 4;
    move |x, y| (3..=last_land_row).contains(&y) && (x % 3 != 0 || y % 3 != 0)
}

/// Land at stretches of the first and last rows inside the border, apart from the land
/// between them.
fn poles_apart(map_size: MapSize) -> impl Fn(usize, usize) -> bool {
    let last_row = map_size.height as usize - 2;
    move |x, y| {
        let is_pole = (y == 1 || y == last_row) && (x % 9) < 4;
        let is_middle = (y > 4 && y + 4 < last_row) && (8..30).contains(&x);
        is_pole || is_middle
    }
}

/// Lands in an ocean and land to the edges on two map sizes, whose first and last rows
/// inside the border are poles of their own; islands too many to number; stripes of land
/// that join only corner to corner; lakes too many to number; two regions joined while
/// the numbers past them are taken; stretches of land on the poles apart from the rest;
/// and a map of nothing but ocean. A region past 15 whose count is nought is not met: a
/// region's count is odd after each square it gains, so no doubling brings it to nought.
#[test]
fn map_find_continents_matches_the_original() {
    const MAP_SIZES: [MapSize; 2] = [
        MapSize {
            width: 58,
            height: 72,
        },
        MapSize {
            width: 40,
            height: 30,
        },
    ];
    let mut maps = Vec::new();
    for map_size in MAP_SIZES {
        maps.push((map_size, land_in_an_ocean(map_size, false)));
        maps.push((map_size, land_in_an_ocean(map_size, true)));
        maps.push((map_size, scattered_islands(map_size)));
        maps.push((map_size, vec![OCEAN_BYTE; SITES_BYTES]));
        maps.push((map_size, map_drawn_by(map_size, |x, y| (x + y) % 4 == 0)));
        maps.push((
            map_size,
            map_drawn_by(map_size, lakes_off_the_poles(map_size)),
        ));
        maps.push((map_size, map_drawn_by(map_size, poles_apart(map_size))));
    }
    let large_map = MAP_SIZES[0];
    maps.push((
        large_map,
        map_drawn_by(large_map, joined_arms_beside_islands),
    ));
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (variant, (map_size, terrain)) in maps.into_iter().enumerate() {
        let is_sent_away = variant % 3 == 1;
        for number in [map_size.width, map_size.height, i16::from(is_sent_away)] {
            oracle_input.extend(number.to_le_bytes());
        }
        oracle_input.extend(&terrain);
        let mut game = game_with_patterned_sites(map_size, is_sent_away);
        game.map.terrain = terrain;
        game.map.continents = patterned_plane(SITES_PATTERN_SALT + 1);
        let mut system = noting_system(0);
        let answer = map_find_continents(&mut game, &mut system, &Controls::default());
        ported_results.extend(answer.to_le_bytes());
        for size in game.regions.sizes {
            ported_results.extend(size.to_le_bytes());
        }
        ported_results.extend(&game.map.continents);
        ported_results.extend(sites_and_calls(&game, &system));
    }
    assert_matches_original("map_find_continents", &oracle_input, &ported_results);
}

/// A feature plane where each square is raised by the pattern, or not at all one time in
/// `unraised_one_in`.
fn raised_land(unraised_one_in: usize) -> Vec<u8> {
    (0..SITES_BYTES)
        .map(|position| {
            let raised = pattern_byte(position, FEATURES_PATTERN_SALT);
            if usize::from(raised) % unraised_one_in == 0 {
                0
            } else {
                raised
            }
        })
        .collect()
}

/// Strokes that pick unraised land, on land mostly unraised and on land with few squares
/// unraised, and strokes that do not, with each choice of the land's spread; the brush
/// bounds the map is made with; seeds at each end of their range and between, on two map
/// sizes; a land count about to pass the largest a 16-bit number holds.
#[test]
fn elevate_matches_the_original() {
    const MAP_SIZES: [MapSize; 2] = [
        MapSize {
            width: 58,
            height: 72,
        },
        MapSize {
            width: 40,
            height: 30,
        },
    ];
    const SEEDS: [u16; 10] = [1, 2, 3, 5, 8, 777, 4321, 12345, 0x7fff, 0xffff];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for map_size in MAP_SIZES {
        let (width, height) = (map_size.width, map_size.height);
        let bounds = [3, width - 6, 5, height - 6];
        let strokes = [
            (1, 0, 2),
            (1, 1, 30),
            (0, 0, 2),
            (0, 1, 2),
            (0, 2, 2),
            (0, 3, 2),
        ];
        for (pick_land, land_spread, unraised_one_in) in strokes {
            let features = raised_land(unraised_one_in);
            for (variant, seed) in SEEDS.into_iter().enumerate() {
                let is_sent_away = variant == 2;
                let land_count: i16 = if variant == 9 { i16::MAX - 20 } else { 100 };
                let numbers = [
                    width,
                    height,
                    width / 2,
                    height / 2,
                    i16::from(is_sent_away),
                    bounds[0],
                    bounds[1],
                    bounds[2],
                    bounds[3],
                    seed as i16,
                    pick_land,
                    land_spread,
                    land_count,
                ];
                for number in numbers {
                    oracle_input.extend(number.to_le_bytes());
                }
                oracle_input.extend(&features);
                let mut game = game_with_patterned_sites(map_size, is_sent_away);
                game.map.features = features.clone();
                game.steps.column_steps = COMPASS_COLUMN_STEPS;
                game.steps.row_steps = COMPASS_ROW_STEPS;
                game.brush_bounds = BrushBounds {
                    west: bounds[0] as i8,
                    east: bounds[1] as i8,
                    north: bounds[2] as i8,
                    south: bounds[3] as i8,
                };
                game.random = RandomGenerator::seeded_with(seed);
                game.world_options[1] = land_spread;
                game.land_count = land_count;
                let mut system = noting_system(0);
                elevate(&mut game, &mut system, &Controls::default(), pick_land);
                ported_results.extend(&game.map.features);
                ported_results.extend(game.land_count.to_le_bytes());
                ported_results.extend(sites_and_calls(&game, &system));
                ported_results.extend(game.random.state.to_le_bytes());
            }
        }
    }
    assert_matches_original("elevate", &oracle_input, &ported_results);
}

/// New worlds with each value of each world option and of the land's spread, on the usual
/// map and a smaller one, two seeds each, each power the player's, the opening sometimes
/// sent away; and loaded maps of land in an ocean and of land to the edges. The oracle
/// clears its stack before each call, so that where the first scattered point is a
/// mountain the original finds the chances nought, as the port takes them (B95).
#[test]
fn build_map_matches_the_original() {
    const MAP_SIZES: [MapSize; 2] = [
        MapSize {
            width: 58,
            height: 72,
        },
        MapSize {
            width: 40,
            height: 30,
        },
    ];
    const SEEDS: [u16; 2] = [7, 0xbeef];
    const TERRAIN_KINDS: usize = 29;
    const FEATURES_SALT: usize = SITES_PATTERN_SALT + 3;
    const CONTINENTS_SALT: usize = SITES_PATTERN_SALT + 1;
    let terrain_resources: [i16; TERRAIN_KINDS] =
        std::array::from_fn(|kind| (kind * 5 % 14) as i16);
    let mut cases = Vec::new();
    for map_size in MAP_SIZES {
        for land_mass in 0..3 {
            for land_spread in 0..3 {
                let world_options = [
                    land_mass,
                    land_spread,
                    (land_mass + land_spread) % 3,
                    (land_mass + 2 * land_spread) % 3,
                ];
                for seed in SEEDS {
                    let terrain = land_in_an_ocean(map_size, false);
                    cases.push((map_size, world_options, seed, false, terrain));
                }
            }
        }
        for is_land_to_the_edges in [false, true] {
            for seed in SEEDS {
                let terrain = land_in_an_ocean(map_size, is_land_to_the_edges);
                cases.push((map_size, [1, 1, 1, 1], seed, true, terrain));
            }
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (variant, (map_size, world_options, seed, is_loaded, terrain)) in
        cases.into_iter().enumerate()
    {
        let map_bytes = (map_size.width * map_size.height) as u16;
        let is_sent_away = variant % 5 == 1;
        let player_nation = (variant % 4) as i16;
        let numbers = [
            map_size.width,
            map_size.height,
            map_bytes as i16,
            world_options[0],
            world_options[1],
            world_options[2],
            world_options[3],
            seed as i16,
            i16::from(is_sent_away),
            player_nation,
            i16::from(is_loaded),
        ];
        for number in numbers.into_iter().chain(terrain_resources) {
            oracle_input.extend(number.to_le_bytes());
        }
        oracle_input.extend(&terrain);
        let mut game = game_with_patterned_sites(map_size, is_sent_away);
        game.map.terrain = terrain;
        game.map.features = patterned_plane(FEATURES_SALT);
        game.map.continents = patterned_plane(CONTINENTS_SALT);
        game.map_bytes = u32::from(map_bytes);
        game.steps.column_steps = COMPASS_COLUMN_STEPS;
        game.steps.row_steps = COMPASS_ROW_STEPS;
        game.steps.side_column_steps = SIDE_COLUMN_STEPS;
        game.steps.side_row_steps = SIDE_ROW_STEPS;
        game.steps.field_column_steps = RING_COLUMN_STEPS;
        game.steps.field_row_steps = RING_ROW_STEPS;
        game.world_options = world_options;
        game.terrain_bonuses[..TERRAIN_KINDS].copy_from_slice(&terrain_resources);
        write_i16(
            &mut game.header.0,
            HEADER_PLAYER_NATION_OFFSET,
            player_nation,
        );
        game.random = RandomGenerator::seeded_with(seed);
        let mut system = noting_system(0);
        build_map(
            &mut game,
            &mut system,
            &Controls::default(),
            i16::from(is_loaded),
        );
        for plane in [&game.map.terrain, &game.map.features, &game.map.continents] {
            ported_results.extend(plane);
        }
        ported_results.extend(game.land_count.to_le_bytes());
        ported_results.extend(game.scenery_seed.to_le_bytes());
        for size in game.regions.sizes {
            ported_results.extend(size.to_le_bytes());
        }
        let bounds = game.brush_bounds;
        ported_results
            .extend([bounds.west, bounds.east, bounds.north, bounds.south].map(|edge| edge as u8));
        for nation in &game.nations {
            ported_results.push(nation.0[START_COLUMN_OFFSET]);
            ported_results.push(nation.0[START_ROW_OFFSET]);
        }
        ported_results.extend(sites_and_calls(&game, &system));
        ported_results.extend(game.random.state.to_le_bytes());
    }
    assert_matches_original("build_map", &oracle_input, &ported_results);
}

/// Up to twelve checks in a row from the first page, with the clock moving on by more and
/// by less than the time between pages, and standing still; a first check before any page,
/// at the time between pages since the last and one tick short of it, and with the clock
/// gone back past it; the tenth page next and every page past it; the pages over before
/// the first check; the opening sent away or not, with the flag 1 and otherwise. Each case
/// is compared a stretch of calls at a time.
#[test]
fn build_check_matches_the_original() {
    let mut cases = Vec::new();
    let mut variant = 0;
    let starts: [(i16, i32, i32); 7] = [
        (0, -1, 0),
        (0, 1000, 1600),
        (0, 1000, 1599),
        (0, 1000, 400),
        (9, -1, 50),
        (10, -1, 50),
        (12, 30, 700),
    ];
    for (next_page, last_shown, first_ticks) in starts {
        for (step, checks) in [(600, 12), (650, 4), (599, 3), (0, 2), (1200, 1)] {
            for (flag, sent_away, over) in [
                (1, false, false),
                (1, true, false),
                (0, true, false),
                (2, true, false),
                (0, false, true),
            ] {
                variant += 1;
                let case = CheckCase {
                    flag,
                    sent_away,
                    over,
                    next_page,
                    last_shown,
                    first_ticks,
                    step,
                    checks,
                    opening: OpeningGiven::of_variant(variant, (variant % 4) as i16),
                };
                let calls_made = case.checked().2.calls.len();
                cases.extend(in_stretches(case, calls_made, |case, first_call| {
                    case.opening.first_call = first_call;
                }));
            }
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in &cases {
        oracle_input.extend(case.oracle_input());
        ported_results.extend(case.ported_answer());
    }
    assert_matches_original("build_check", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "declaration_of_independence reads the class of character 0x80")]
fn declaration_of_independence_refuses_a_character_before_the_class_table() {
    let mut dice = Dice(1);
    let case = SigningCase {
        player: 0,
        names: leader_names_with(&mut dice, 0, b"Ab\x80", b"a"),
        answer: 1,
        first_call: 0,
    };
    case.ported_calls();
}

#[test]
#[should_panic(expected = "declaration_of_independence reads byte 208 of a table that holds 208")]
fn declaration_of_independence_refuses_a_name_running_out_of_the_table() {
    let mut case = SigningCase {
        player: 3,
        names: [b'a'; LEADER_NAMES_BYTES],
        answer: 1,
        first_call: 0,
    };
    case.names[0] = 0;
    case.ported_calls();
}

#[test]
#[should_panic(
    expected = "declaration_of_independence copies a name of 80 bytes and its terminator into a buffer of 80"
)]
fn declaration_of_independence_refuses_a_name_longer_than_its_buffer() {
    let mut dice = Dice(1);
    let case = SigningCase {
        player: 0,
        names: leader_names_with(&mut dice, 0, &[b'a'; 80], b"a"),
        answer: 1,
        first_call: 0,
    };
    case.ported_calls();
}

/// A case of wipe_rows and DoFizzle, as `oracle/groups/window_system.c` reads it.
#[derive(Clone)]
struct WipeCase {
    random: u32,
    wipe: Wipe,
    delay: i16,
    from_pixels: u32,
    from_rows: u32,
    onto_pixels: u32,
    onto_rows: u32,
    onto_surface: u32,
    onto_window: u32,
}

impl WipeCase {
    fn oracle_input(&self) -> Vec<u8> {
        let wipe = &self.wipe;
        let mut bytes = self.random.to_le_bytes().to_vec();
        let area = wipe.area;
        for number in [
            area.left,
            area.top,
            area.right,
            area.bottom,
            wipe.x,
            wipe.y,
            wipe.transparent_color,
            wipe.rows_at_a_time,
            self.delay,
        ] {
            bytes.extend(number.to_le_bytes());
        }
        for number in [
            self.from_pixels,
            self.from_rows,
            self.onto_pixels,
            self.onto_rows,
            self.onto_surface,
            self.onto_window,
        ] {
            bytes.extend(number.to_le_bytes());
        }
        bytes
    }

    fn from(&self) -> Port {
        Port {
            pixels: FarPointer(self.from_pixels),
            rows: FarPointer(self.from_rows),
            ..Port::default()
        }
    }

    fn onto(&self) -> GameWindowParts {
        GameWindowParts {
            port: Port {
                pixels: FarPointer(self.onto_pixels),
                rows: FarPointer(self.onto_rows),
                window: WindowRef(self.onto_surface),
                ..Port::default()
            },
            screen: Screen {
                window: WindowRef(self.onto_window),
                ..Screen::default()
            },
            table: EventTable::EMPTY,
            events: EventWindow::default(),
            dialog: DialogWindow::default(),
            game: GameWindow::default(),
        }
    }
}

/// Areas of no size, of one row, of one column and of several of each, rows brought over
/// one, a few and more than there are at a time, with no colour left out and with one, and
/// with and without a wait between passes. The tall area draws, from each random state, a
/// number whose scaling rounds down differently from a division by one less; it is brought
/// over many rows at a time, as the oracle counts the calls on the system in one byte.
fn wipe_cases() -> Vec<WipeCase> {
    const RANDOM_STATES: [u32; 3] = [0, 0x56da_ebe3, 0x1234_5678];
    const AREAS: [[i16; 4]; 7] = [
        [0, 0, 0, 0],
        [2, 3, 10, 9],
        [0, 0, 17, 23],
        [5, 5, 5, 30],
        [1, 2, 33, 3],
        [-4, 7, 3, 8],
        [10, 20, 11, 60],
    ];
    const ROWS_AT_A_TIME: [i16; 4] = [1, 3, 8, 0x40];
    const TRANSPARENT_COLORS: [i16; 3] = [-1, 0, 0xcc];
    const DELAYS: [i16; 2] = [0, 3];
    const TALL_AREA: Rect = Rect {
        left: 0,
        top: 0,
        right: 64,
        bottom: 200,
    };
    const TALL_ROWS_AT_A_TIME: i16 = 0x40;
    let mut cases = Vec::new();
    for (place, [left, top, right, bottom]) in AREAS.into_iter().enumerate() {
        for (pace, rows_at_a_time) in ROWS_AT_A_TIME.into_iter().enumerate() {
            let variant = place + pace;
            cases.push(WipeCase {
                random: RANDOM_STATES[variant % RANDOM_STATES.len()],
                wipe: Wipe {
                    area: Rect {
                        left,
                        top,
                        right,
                        bottom,
                    },
                    x: 100 + variant as i16,
                    y: -2 + variant as i16,
                    transparent_color: TRANSPARENT_COLORS[variant % TRANSPARENT_COLORS.len()],
                    rows_at_a_time,
                },
                delay: DELAYS[variant % DELAYS.len()],
                from_pixels: 0x0101_0000 + variant as u32,
                from_rows: 0x0202_0000 + variant as u32,
                onto_pixels: 0x0303_0000 + variant as u32,
                onto_rows: 0x0404_0000 + variant as u32,
                onto_surface: 0x0505_0000 + variant as u32,
                onto_window: 0x0606_0000 + variant as u32,
            });
        }
    }
    let mut no_rows_at_a_time = cases[0].clone();
    no_rows_at_a_time.wipe.rows_at_a_time = 0;
    cases.push(no_rows_at_a_time);
    for (variant, random) in RANDOM_STATES.into_iter().enumerate() {
        let mut tall = cases[variant].clone();
        tall.random = random;
        tall.wipe.area = TALL_AREA;
        tall.wipe.rows_at_a_time = TALL_ROWS_AT_A_TIME;
        cases.push(tall);
    }
    cases
}

/// Compares the random numbers after and the calls on the system of `wipe` over each case.
fn assert_wipes_as_the_original(
    routine: &str,
    wipe: impl Fn(&WipeCase, &mut RandomGenerator, &mut NotingSystem),
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in wipe_cases() {
        oracle_input.extend(case.oracle_input());
        let mut random = RandomGenerator { state: case.random };
        let mut system = DrawnCase::PLAIN.system();
        wipe(&case, &mut random, &mut system);
        ported_results.extend(random.state.to_le_bytes());
        extend_with_calls(&mut ported_results, &system);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn wipe_rows_matches_the_original() {
    assert_wipes_as_the_original("wipe_rows", |case, random, system| {
        wipe_rows(
            random,
            system,
            &case.from(),
            &case.onto(),
            &case.wipe,
            case.delay,
        );
    });
}

#[test]
fn do_fizzle_matches_the_original() {
    assert_wipes_as_the_original("DoFizzle", |case, random, system| {
        do_fizzle(random, system, &case.from(), &case.onto(), &case.wipe);
    });
}

#[test]
#[should_panic(expected = "wipe_rows would never finish bringing 6 rows over 0 at a time")]
fn wipe_rows_refuses_a_wipe_that_brings_no_rows_over() {
    let case = &wipe_cases()[0];
    let wipe = Wipe {
        area: Rect {
            left: 2,
            top: 3,
            right: 10,
            bottom: 9,
        },
        rows_at_a_time: 0,
        ..case.wipe
    };
    let mut system = DrawnCase::PLAIN.system();
    let mut random = RandomGenerator { state: 0 };
    wipe_rows(
        &mut random,
        &mut system,
        &case.from(),
        &case.onto(),
        &wipe,
        0,
    );
}

/// Matches `oracle/groups/window_system.c`: the window's routines for the mouse before a
/// drag.
const DRAG_MARK_MOVE: Handler = Handler(0x1048_1111);
const DRAG_MARK_UP: Handler = Handler(0x1048_2222);
const DRAG_MARK_CLICK: Handler = Handler(0x1048_3333);

/// The drag cases, with a picture dragged through the oracle's scripted moves and let go,
/// and the system answering the scale pictures are drawn at with the mouse's x and y.
#[test]
fn col_child_drag_icon_matches_the_original() {
    assert_drawn_with_more_as_the_original(
        "ColChild_DragIcon",
        &drag_cases(),
        |case, game, system| {
            let mut window = ChildWindowParts {
                window: GameWindowParts {
                    port: case.port(),
                    screen: case.screen(),
                    table: EventTable::EMPTY,
                    events: EventWindow::default(),
                    dialog: DialogWindow::default(),
                    game: GameWindow::default(),
                },
                frame: ChildWindow {
                    dropped: case.more[7],
                    ..case.frame()
                },
                message: OwnMessage::BLANK,
                minimize_button: ImageButton::default(),
            };
            let handlers = &mut window.window.table.handlers;
            handlers[Event::MouseMove as usize] = DRAG_MARK_MOVE;
            handlers[Event::LeftButtonUp as usize] = DRAG_MARK_UP;
            handlers[Event::LeftClick as usize] = DRAG_MARK_CLICK;
            game.icon_drag.dropped_x = case.more[5];
            game.icon_drag.dropped_y = case.more[6];
            let mut sprite = game.icon_sprites[case.more[4] as usize];
            system.pair = (case.numbers[0], case.numbers[1]);
            let (x, y) = col_child_drag_icon(game, system, &mut window, &mut sprite);
            let handlers = window.window.table.handlers;
            let drag = &game.icon_drag;
            let mut state: Vec<u8> = [x, y].into_iter().flat_map(i16::to_le_bytes).collect();
            for event in [Event::MouseMove, Event::LeftButtonUp, Event::LeftClick] {
                state.extend(handlers[event as usize].0.to_le_bytes());
            }
            state.extend(
                [drag.keeper_area, drag.picture_area]
                    .iter()
                    .flat_map(|area| [area.left, area.top, area.right, area.bottom])
                    .chain([drag.dropped_x, drag.dropped_y, window.frame.dropped])
                    .flat_map(i16::to_le_bytes),
            );
            (NO_NUMBERS, state)
        },
    );
}

#[test]
fn col_child_drag_icon_mup_matches_the_original() {
    assert_drawn_with_more_as_the_original(
        "ColChild_DragIconMUp",
        &drag_cases(),
        |case, game, system| {
            let state = drag_over_the_window(case, game, system, |game, system, child| {
                let [x, y, ..] = case.numbers;
                col_child_drag_icon_mup(game, system, &case.port(), &case.screen(), child, x, y);
            });
            (NO_NUMBERS, state)
        },
    );
}

#[test]
fn col_child_drag_icon_move_matches_the_original() {
    assert_drawn_with_more_as_the_original(
        "ColChild_DragIconMove",
        &drag_cases(),
        |case, game, system| {
            let state = drag_over_the_window(case, game, system, |game, system, child| {
                let [x, y, ..] = case.numbers;
                col_child_drag_icon_move(game, system, &case.port(), &case.screen(), child, x, y);
            });
            (NO_NUMBERS, state)
        },
    );
}

#[test]
#[should_panic(expected = "ColChild_DragIconMove reads the window whose event is handled")]
fn col_child_drag_icon_move_refuses_to_run_with_no_event_handled() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    let mut system = case.system();
    let child = ChildWindow::default();
    col_child_drag_icon_move(
        &mut game,
        &mut system,
        &case.port(),
        &case.screen(),
        &child,
        0,
        0,
    );
}

#[test]
#[should_panic(expected = "ColChild_DrawAll reads the window whose event is handled")]
fn col_child_draw_all_refuses_to_run_with_no_event_handled() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    let mut system = case.system();
    let (port, mut child, title) = put_title_bar_case_into(&mut game, &mut system, &case);
    col_child_draw_all(
        &mut game,
        &mut system,
        &port,
        &case.screen(),
        &mut child,
        &Control::default(),
        &title,
    );
}

#[test]
#[should_panic(expected = "ColChild_OnSize reads the window whose event is handled")]
fn col_child_on_size_refuses_to_run_with_no_event_handled() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    let mut system = case.system();
    let (port, mut child, title) = put_title_bar_case_into(&mut game, &mut system, &case);
    col_child_on_size(
        &mut game,
        &mut system,
        &port,
        &case.screen(),
        &mut child,
        &title,
        0,
    );
}

#[test]
#[should_panic(expected = "ColChild_DrawTitleBar divides a length of 640 by a tile of 0")]
fn a_title_bar_of_tiles_without_width_is_refused() {
    let case = DrawnCase {
        numbers: [1, 0, 16, 1, 0, 0],
        ..DrawnCase::PLAIN
    };
    let mut game = case.game();
    let mut system = case.system();
    draw_title_bar_case(&case, &mut game, &mut system);
}

fn draw_frame_case(case: &DrawnCase, game: &mut Game, system: &mut NotingSystem) -> [i16; 2] {
    let [height, tile_width, tile_height, title_choice, ..] = case.numbers;
    let port = Port {
        height,
        ..case.port()
    };
    let child = ChildWindow {
        tile_width,
        tile_height,
        ..case.frame()
    };
    let mut title = [0; TITLE_BYTES_OF_A_CHILD];
    let chosen = TITLE_BAR_TITLES[title_choice as usize];
    title[..chosen.len()].copy_from_slice(chosen);
    let [left, top, right, bottom, ..] = case.more;
    system.desktop = Rect {
        left,
        top,
        right,
        bottom,
    };
    let mut background_tile = [Sprite::EMPTY];
    number_pictures(&mut background_tile, BACKGROUND_TILE_PICTURE);
    game.background_tile = background_tile[0];
    col_child_draw_non_client(game, system, &port, &child, &title);
    NO_NUMBERS
}

/// Widths, heights and tiles are chosen so no frame is more than fifty tiles round, the
/// most the comparison takes in calls.
#[test]
fn col_child_draw_non_client_matches_the_original() {
    const WIDTHS: [i16; 5] = [640, 333, 0, 64, -41];
    const HEIGHTS: [i16; 5] = [0, 1, 200, -5, 480];
    const TILE_WIDTHS: [i16; 4] = [32, 50, 700, -16];
    const TILE_HEIGHTS: [i16; 4] = [32, 60, -3, 481];

    let mut dice = Dice(0xf4a3);
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for port_width in WIDTHS {
            for height in HEIGHTS {
                for tile_width in TILE_WIDTHS {
                    for tile_height in TILE_HEIGHTS {
                        let title = dice.roll(TITLE_BAR_TITLES.len() as u32) as i16;
                        let clip = [
                            dice.pick(&[0, 2, -7]),
                            dice.pick(&[0, 2, 30]),
                            dice.pick(&[640, 100, 0]),
                            dice.pick(&[480, 30, -1]),
                        ];
                        cases.push(DrawnCase {
                            port_width,
                            numbers: [height, tile_width, tile_height, title, 0, 0],
                            more: [clip[0], clip[1], clip[2], clip[3], 0, 0, 0, 0, 0, 0],
                            ..window
                        });
                    }
                }
            }
        }
    }
    assert_drawn_as_the_original("ColChild_DrawNonClient", &cases, draw_frame_case);
}

#[test]
#[should_panic(expected = "ColChild_DrawNonClient divides a length of 1 by a tile of 0")]
fn a_frame_of_tiles_without_height_is_refused() {
    let case = DrawnCase {
        numbers: [1, 16, 0, 1, 0, 0],
        ..DrawnCase::PLAIN
    };
    let mut game = case.game();
    let mut system = case.system();
    draw_frame_case(&case, &mut game, &mut system);
}

/// Matches `oracle/groups/window_system.c`.
const FORT_COLONY: i16 = 1;
const FORT_NAMES: [&[u8]; 3] = [b"", b"Jamestown", b"Saint Augustine de Flor"];
const MAP_PORT_SURFACE: WindowRef = WindowRef(0x6060);
const LAST_SEEN_LEVELS: [u8; 4] = [2, 3, 4, 5];
const HEADER_PLAYER_NATION_OFFSET: usize = 24;
const HEADER_MOTHER_COUNTRY_OFFSET: usize = 82;

fn draw_fort_case(case: &DrawnCase, game: &mut Game, system: &mut NotingSystem) -> [i16; 2] {
    use colonization_rules::colony::*;

    let (numbers, more) = (case.numbers, case.more);
    let colony = &mut game.colonies[FORT_COLONY as usize].0;
    colony.fill(0);
    let name = FORT_NAMES[more[9] as usize];
    colony[NAME_OFFSET..][..name.len()].copy_from_slice(name);
    colony[NATION_OFFSET] = low_byte(numbers[2]) as u8;
    colony[STATUS_OFFSET] = high_byte(numbers[2]) as u8;
    colony[POPULATION_OFFSET] = low_byte(numbers[3]) as u8;
    colony[BUILDING_BITS_OFFSET] = high_byte(numbers[3]) as u8;
    colony[POPULATION_SEEN_OFFSET..][..2].copy_from_slice(&numbers[4].to_le_bytes());
    colony[POPULATION_SEEN_OFFSET + 2..][..2].copy_from_slice(&numbers[5].to_le_bytes());
    colony[BUILDINGS_SEEN_OFFSET..][..4].copy_from_slice(&LAST_SEEN_LEVELS);

    let header = &mut game.header.0;
    for (offset, value) in [
        (HEADER_VIEW_NATION_OFFSET, more[0]),
        (HEADER_REVEAL_ALL_OFFSET, more[1]),
        (HEADER_GAME_FLAGS_OFFSET, more[2]),
        (HEADER_PLAYER_NATION_OFFSET, more[3]),
        (HEADER_MOTHER_COUNTRY_OFFSET, more[4]),
    ] {
        header[offset..][..2].copy_from_slice(&value.to_le_bytes());
    }
    game.map_zoom = more[5];
    game.view.square_width = more[6];
    game.view.square_height = more[7];
    game.text_color = more[8] as u8;
    game.map_drawing.port = Port {
        window: MAP_PORT_SURFACE,
        ..Port::default()
    };

    fort_draw(
        game,
        system,
        &case.port(),
        FORT_COLONY,
        case.inside[0],
        case.inside[1],
        numbers[0],
        low_byte(numbers[1]) != 0,
        high_byte(numbers[1]) != 0,
    );
    let seen = &game.colonies[FORT_COLONY as usize].0[POPULATION_SEEN_OFFSET..];
    [
        i16::from_le_bytes([seen[0], seen[1]]),
        i16::from_le_bytes([seen[2], seen[3]]),
    ]
}

/// Owners past the thirteen flags are left out: the original reads past its pictures for
/// them, and the port refuses them. Viewers are the four powers, whose last sight of the
/// colony is kept.
#[test]
fn fort_draw_matches_the_original() {
    const CASES_EACH: usize = 3000;

    let mut dice = Dice(0x5f07);
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for _ in 0..CASES_EACH {
            let power = |dice: &mut Dice| dice.roll(4) as i16;
            let any_nation = dice.roll(13) as i16;
            let owner = dice.pick(&[0, 1, 2, 3, any_nation]);
            let seen = |dice: &mut Dice| dice.pick(&[0, 0, 3, 0x80, 0xff]);
            let square = dice.pick(&[16, 8, 32, 7]);
            let numbers = [
                dice.pick(&[-1, 0, 3, 4, 5, 6, 8, 9, 10, 12, 13, 99, 100, 101]),
                byte_pair(dice.pick(&[0, 1, 0x40]), dice.pick(&[0, 1, 0x80])),
                byte_pair(owner, dice.pick(&[0, 2, 4, 6, 0xfb, 0xff])),
                byte_pair(
                    dice.pick(&[0, 1, 9, 127, -1, -128]),
                    dice.pick(&[0, 1, 2, 3, 4, 7, 8, 0xff]),
                ),
                byte_pair(seen(&mut dice), seen(&mut dice)),
                byte_pair(seen(&mut dice), seen(&mut dice)),
            ];
            let [viewer, player, mother_country] = [(); 3].map(|_| {
                let any_power = power(&mut dice);
                dice.pick(&[any_power, owner])
            });
            let more = [
                viewer,
                dice.pick(&[0, 0, 1, 0x100]),
                dice.pick(&[0, 1, 0x2001, 0x2000]),
                player,
                mother_country,
                dice.pick(&[-1, 0, 1, 2, 3, 15, 16, 17]),
                dice.pick(&[square, -square, 0]),
                dice.pick(&[square, 5, -3]),
                dice.roll(0x100) as i16,
                dice.roll(3) as i16,
            ];
            cases.push(DrawnCase {
                numbers,
                more,
                ..window
            });
        }
    }
    assert_drawn_as_the_original("FortDraw", &cases, draw_fort_case);
}

#[test]
#[should_panic(expected = "FortDraw draws picture 132 of the row pictures")]
fn an_owner_past_the_flags_is_refused() {
    let case = DrawnCase {
        numbers: [8, 0, 13, 0, 0, 0],
        ..DrawnCase::PLAIN
    };
    let mut game = case.game();
    let mut system = case.system();
    draw_fort_case(&case, &mut game, &mut system);
}

/// Matches `oracle/groups/window_system.c`.
const COLONY_SLOTS: usize = 6;
const COLONY_MAP_COLUMNS: i16 = 6;
const COLONY_MAP_ROWS: i16 = 6;
const HEADER_COLONY_COUNT_OFFSET: usize = 30;
const COLONY_MAP_SQUARES: usize = (COLONY_MAP_COLUMNS * COLONY_MAP_ROWS) as usize;
const SLOT_NAMES: [&[u8]; COLONY_SLOTS] = [
    b"Jamestown",
    b"Plymouth",
    b"Boston",
    b"Saint Augustine de Flor",
    b"",
    b"Quebec",
];

const ROUTE_BYTES: usize = 74;
const FIRST_NATION_NAME_TEXT: i16 = 40;
const HEADER_TURN_NATION_OFFSET: usize = 20;
const ROUTE_NAME_BYTES: usize = 33;
const ROUTE_STOP_COUNT_OFFSET: usize = 33;
const ROUTE_STOPS_OFFSET: usize = 34;
const ROUTE_STOP_BYTES: usize = 10;
const EUROPE_STOP: i16 = 0x3e7;

struct RouteCase {
    drawn: DrawnCase,
    route: [u8; ROUTE_BYTES],
}

impl DrawnCaseWithMore for RouteCase {
    fn drawn(&self) -> &DrawnCase {
        &self.drawn
    }

    fn more_input(&self) -> Vec<u8> {
        self.route.to_vec()
    }
}

/// A route of `stop_count` stops, each at a colony or at the port in Europe, with counts
/// of orders of every value in either half of its count byte and orders of every goods.
fn drawn_route(dice: &mut Dice, stop_count: u8) -> [u8; ROUTE_BYTES] {
    let mut route = [0u8; ROUTE_BYTES];
    for byte in &mut route[..ROUTE_NAME_BYTES] {
        *byte = dice.roll(256) as u8;
    }
    route[ROUTE_STOP_COUNT_OFFSET] = stop_count;
    for stop in route[ROUTE_STOPS_OFFSET..].chunks_mut(ROUTE_STOP_BYTES) {
        let colony = if dice.one_in(4) {
            EUROPE_STOP
        } else {
            dice.roll(COLONY_SLOTS as u32) as i16
        };
        stop[..2].copy_from_slice(&colony.to_le_bytes());
        for byte in &mut stop[2..] {
            *byte = dice.roll(256) as u8;
        }
    }
    route
}

/// Routes of none to four stops, as the first route and the eleventh; rows starting high
/// and low; each nation on turn.
///
/// Left out: more stops than the last route's record holds, which would be read past the
/// table of routes.
#[test]
fn report_win_trade_route1_matches_the_original() {
    let mut dice = Dice(0x7a0e);
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for route in [0i16, 10] {
            for stop_count in 0..=4u8 {
                for first_row_down in [0i16, 120] {
                    for _ in 0..3 {
                        cases.push(RouteCase {
                            drawn: DrawnCase {
                                numbers: [route, first_row_down, dice.roll(4) as i16, 0, 0, 0],
                                ..window
                            },
                            route: drawn_route(&mut dice, stop_count),
                        });
                    }
                }
            }
        }
    }
    assert_drawn_with_more_as_the_original(
        "ReportWin_TradeRoute1",
        &cases,
        |case, game, system| {
            use colonization_rules::colony::NAME_OFFSET;

            let [route, first_row_down, turn_nation, ..] = case.drawn.numbers;
            for (slot, name) in SLOT_NAMES.iter().enumerate() {
                let colony = &mut game.colonies[slot].0;
                colony.fill(0);
                colony[NAME_OFFSET..][..name.len()].copy_from_slice(name);
            }
            for (nation, word) in game.nation_names.iter_mut().enumerate() {
                *word = FIRST_NATION_NAME_TEXT + nation as i16;
            }
            game.header.0[HEADER_TURN_NATION_OFFSET..][..2]
                .copy_from_slice(&turn_nation.to_le_bytes());
            game.routes[route as usize].0 = case.route;
            set_dest(game, route);
            game.current.route_stop = -1;
            let drawn = case.drawn();
            report_win_trade_route1(game, system, &drawn.port(), &drawn.frame(), first_row_down);
            ([game.current.route_stop, 0], Vec::new())
        },
    );
}

/// ReportWin_TradeRoute2 with tiles that fit a whole number of times, with some room left,
/// not at all, of no height where no column fits, and of a negative width; inside the
/// plain report and one where the close button's edges wrap past 16 bits; with the close
/// button made before and not. Tiles small enough to draw more pictures than are compared
/// are left out.
#[test]
fn report_win_trade_route2_matches_the_original() {
    const TILE_SIZES: [(i16, i16); 6] = [
        (64, 64),
        (100, 37),
        (588, 388),
        (700, 500),
        (700, 0),
        (-64, 64),
    ];
    const WRAPPING_INSIDE: [i16; 4] = [i16::MIN, i16::MIN, -32_700, -32_700];
    const CLOSE_BUTTON_MADE_BEFORE: FarPointer = FarPointer(0x0c10_5e00);

    let mut cases = Vec::new();
    for inside in [DrawnCase::PLAIN.inside, WRAPPING_INSIDE] {
        for (tile_width, tile_height) in TILE_SIZES {
            for made_before in [0, 1] {
                let mut case = DrawnCase::PLAIN;
                case.inside = inside;
                case.numbers[..3].copy_from_slice(&[tile_width, tile_height, made_before]);
                cases.push(case);
            }
        }
    }
    assert_drawn_with_more_as_the_original(
        "ReportWin_TradeRoute2",
        &cases,
        |case, game, system| {
            let [tile_width, tile_height, made_before, ..] = case.numbers;
            number_pictures(
                std::slice::from_mut(&mut game.background_tile),
                BACKGROUND_TILE_PICTURE,
            );
            game.background_tile.area.right = tile_width;
            game.background_tile.area.bottom = tile_height;
            let mut window = ReportWindowParts {
                child: child_window_of_all_bytes(0).0,
                close_button: filled_image_button(0),
                report: ReportWindow::default(),
            };
            window.child.window.port = case.port();
            window.child.frame = case.frame();
            window.child.window.dialog.first_control = FarPointer::NONE;
            let given_button = if made_before != 0 {
                CLOSE_BUTTON_MADE_BEFORE
            } else {
                FarPointer::NONE
            };
            window.report.made_buttons.extra = given_button;
            let mut controls = Controls::default();
            report_win_trade_route2(game, system, &mut controls, &mut window);
            let made = window.report.made_buttons.extra;
            let made_close_button = (made != given_button).then_some(made);
            let answer = made_report_button_answer(
                &controls,
                &window.child.window.dialog,
                made_close_button,
                TRADE_ROUTE_EXTRA_CLICK,
            );
            ([0, 0], answer)
        },
    );
}

/// The congress's report as a case gives it, beyond the drawn case's numbers.
struct CongressCase {
    drawn: DrawnCase,
    father_bits: [u8; 4],
    father_count: i16,
    intervention_nation: i16,
    royal_forces: [i16; FORCE_KINDS],
    intervention_forces: [i16; FORCE_KINDS],
    drawings: i16,
}

impl DrawnCaseWithMore for CongressCase {
    fn drawn(&self) -> &DrawnCase {
        &self.drawn
    }

    fn more_input(&self) -> Vec<u8> {
        let numbers = [self.father_count, self.intervention_nation]
            .into_iter()
            .chain(self.royal_forces)
            .chain(self.intervention_forces)
            .chain([self.drawings]);
        self.father_bits
            .into_iter()
            .chain(numbers.flat_map(i16::to_le_bytes))
            .collect()
    }
}

/// Each power; independence and the intervention declared and not, with the cheat menu
/// shown and not; bells none, few and negative, and in a narrow report more than needed; no next father, the
/// first and the last; shares of rebels at both ends and between; populations of none,
/// one and several; fathers none, a line's worth, more than a line and their count;
/// forces none, of every kind, and with counts that sum to nought; the report drawn once
/// and, without forces, twice.
///
/// Left out: rows long enough to draw more pictures than the calls compared, which leaves
/// out many bells in a wide report, and bells or forces whose sums would not fit 16 bits.
#[test]
fn report_win_reports_continental_matches_the_original() {
    const INDEPENDENCE_DECLARED: i16 = 0x0001;
    const INTERVENTION_DECLARED: i16 = 0x0002;
    const CHEAT_MENU_SHOWN: i16 = 0x2000;
    const GAME_FLAGS: [i16; 6] = [
        0,
        INDEPENDENCE_DECLARED,
        INDEPENDENCE_DECLARED | INTERVENTION_DECLARED,
        INTERVENTION_DECLARED,
        CHEAT_MENU_SHOWN,
        INDEPENDENCE_DECLARED | CHEAT_MENU_SHOWN,
    ];
    const BELLS: [i16; 5] = [0, 1, 4, 9, -3];
    const BELLS_IN_A_NARROW_ROW: [i16; 3] = [30, 200, 3000];
    const NARROW_WIDTH: i16 = 60;
    const NEXT_FATHERS: [i16; 3] = [-1, 0, 24];
    const REBEL_SHARES: [i16; 3] = [0, 37, 100];
    const POPULATIONS: [i16; 4] = [0, 1, 3, 6];
    const FATHER_BITS: [[u8; 4]; 4] = [
        [0, 0, 0, 0],
        [0x0f, 0, 0, 0],
        [0x81, 0x40, 0x22, 0x01],
        [0, 0, 0, 0x01],
    ];
    const FORCES: [[i16; FORCE_KINDS]; 4] = [[0; 4], [1, 1, 2, 1], [1, -1, 0, 0], [0, 0, 0, 3]];

    let mut dice = Dice(0xc0de);
    let mut cases = Vec::new();
    let [plain, other] = drawn_windows();
    let mut narrow = DrawnCase::PLAIN;
    narrow.inside[2] = narrow.inside[0] + NARROW_WIDTH;
    let windows = [
        (plain, &BELLS[..]),
        (other, &BELLS[..]),
        (narrow, &BELLS_IN_A_NARROW_ROW[..]),
    ];
    for (window, bells) in windows {
        for game_flags in GAME_FLAGS {
            for drawings in [1, 2] {
                for _ in 0..12 {
                    let nation = dice.roll(4) as i16;
                    let pick = |dice: &mut Dice, choices: &[i16]| {
                        choices[dice.roll(choices.len() as u32) as usize]
                    };
                    let numbers = [
                        nation,
                        game_flags,
                        pick(&mut dice, bells),
                        pick(&mut dice, &NEXT_FATHERS),
                        pick(&mut dice, &REBEL_SHARES),
                        pick(&mut dice, &POPULATIONS),
                    ];
                    let mut case = CongressCase {
                        drawn: DrawnCase { numbers, ..window },
                        father_bits: FATHER_BITS[dice.roll(4) as usize],
                        father_count: dice.roll(3) as i16,
                        intervention_nation: dice.roll(4) as i16,
                        royal_forces: FORCES[dice.roll(4) as usize],
                        intervention_forces: FORCES[dice.roll(4) as usize],
                        drawings,
                    };
                    if drawings > 1 {
                        case.royal_forces = FORCES[0];
                        case.intervention_forces = FORCES[0];
                    }
                    cases.push(case);
                }
            }
        }
    }
    assert_drawn_with_more_as_the_original(
        "ReportWin_ReportsContinental",
        &cases,
        |case, game, system| {
            use colonization_rules::nation::{
                BELLS_OFFSET, FATHER_BITS_OFFSET, FATHER_COUNT_OFFSET, NEXT_FATHER_OFFSET,
            };
            const HEADER_REBEL_SENTIMENT_OFFSET: usize = 80;
            const HEADER_INTERVENTION_NATION_OFFSET: usize = 84;
            const HEADER_ROYAL_FORCES_OFFSET: usize = 90;
            const HEADER_INTERVENTION_FORCES_OFFSET: usize = 98;
            const UNIT_PICTURES: u8 = 0x40;

            let [nation, game_flags, bells, next_father, rebel_share, population] =
                case.drawn.numbers;
            name_the_fathers(game);
            for (record, kind) in game.unit_types.iter_mut().zip(0u8..) {
                record.0[colonization_rules::unit_type::ICON_OFFSET] = UNIT_PICTURES + kind;
            }
            for (picture, number) in game.icon_sprites.iter_mut().zip(0i16..) {
                picture.area.bottom = 8 + number % 5;
            }
            number_the_misc_words(game);
            let header = &mut game.header.0;
            write_i16(header, HEADER_GAME_FLAGS_OFFSET, game_flags);
            write_i16(header, HEADER_REBEL_SENTIMENT_OFFSET, rebel_share);
            write_i16(
                header,
                HEADER_INTERVENTION_NATION_OFFSET,
                case.intervention_nation,
            );
            let forces = [
                (HEADER_ROYAL_FORCES_OFFSET, case.royal_forces),
                (HEADER_INTERVENTION_FORCES_OFFSET, case.intervention_forces),
            ];
            for (offset, counts) in forces {
                for (kind, count) in counts.into_iter().enumerate() {
                    write_i16(header, offset + 2 * kind, count);
                }
            }
            let record = &mut game.nations[nation as usize].0;
            write_i16(record, BELLS_OFFSET, bells);
            write_i16(record, NEXT_FATHER_OFFSET, next_father);
            record[FATHER_BITS_OFFSET..][..4].copy_from_slice(&case.father_bits);
            record[FATHER_COUNT_OFFSET] = case.father_count as u8;
            game.nation_populations[nation as usize] = population as u8;

            let mut window = ReportWindowParts {
                child: child_window_of_all_bytes(0).0,
                close_button: filled_image_button(0),
                report: ReportWindow::default(),
            };
            window.child.window.port = case.drawn.port();
            window.child.frame = case.drawn.frame();
            window.child.window.dialog.first_control = FarPointer::NONE;
            let mut controls = Controls::default();
            for _ in 0..case.drawings {
                report_win_reports_continental(game, system, &mut controls, &mut window, nation);
            }
            let made = window.report.made_buttons.extra;
            let answer = made_report_button_answer(
                &controls,
                &window.child.window.dialog,
                (made != FarPointer::NONE).then_some(made),
                SHOW_FLOOR,
            );
            ([game.congress_nation, game.draw_labels], answer)
        },
    );
}

#[test]
#[should_panic(
    expected = "ReportWin_ReportsContinental reads byte 1282 of a table that holds 1264"
)]
fn a_congress_report_past_the_powers_is_refused() {
    let mut game = DrawnCase::PLAIN.game();
    let mut system = DrawnCase::PLAIN.system();
    let mut window = ReportWindowParts {
        child: child_window_of_all_bytes(0).0,
        close_button: filled_image_button(0),
        report: ReportWindow::default(),
    };
    window.child.window.dialog.first_control = FarPointer::NONE;
    let mut controls = Controls::default();
    report_win_reports_continental(&mut game, &mut system, &mut controls, &mut window, 4);
}

/// Matches `oracle/groups/window_system.c`.
const SCORE_COLONIES: usize = 3;
const SCORE_PEOPLE: usize = 4;
const SCORE_UNITS: usize = 6;
const SCORE_DIFFICULTY_WORDS: i16 = 40;
const SCORE_SEASON_WORDS: i16 = 46;
const SCORE_BELLS_WORD: i16 = 48;
const SCORE_ADJECTIVES: i16 = 50;
const SCORE_UNIT_PICTURES: u8 = 0x40;
const SCORE_COLOUR: u8 = 7;
const SCORE_UNIT_JOBS: [i8; 6] = [0, 1, 2, 3, 4, 5];

/// A colony as a score case gives it: its power, its population and its people's
/// specialities.
#[derive(Clone, Copy)]
struct ScoreColony {
    nation: u8,
    population: i8,
    specialties: [u8; SCORE_PEOPLE],
}

/// A unit as a score case gives it: its owner and flags, its kind and its speciality.
#[derive(Clone, Copy)]
struct ScoreUnit {
    owner_and_flags: u8,
    kind: u8,
    specialty: i8,
}

/// The score as a case gives it, beyond the drawn case's numbers.
struct ScoreCase {
    drawn: DrawnCase,
    declaration: [i8; 2],
    draw: i16,
    power_flags: [u8; 4],
    father_bits: [u8; 4],
    gold: i32,
    villages_burned: u8,
    bells: i16,
    colony_count: i16,
    colonies: [ScoreColony; SCORE_COLONIES],
    unit_count: i16,
    units: [ScoreUnit; SCORE_UNITS],
}

impl DrawnCaseWithMore for ScoreCase {
    fn drawn(&self) -> &DrawnCase {
        &self.drawn
    }

    fn more_input(&self) -> Vec<u8> {
        let mut bytes: Vec<u8> = self.declaration.iter().map(|&byte| byte as u8).collect();
        bytes.extend(self.draw.to_le_bytes());
        bytes.extend(self.power_flags);
        bytes.extend(self.father_bits);
        bytes.extend(self.gold.to_le_bytes());
        bytes.push(self.villages_burned);
        bytes.extend(self.bells.to_le_bytes());
        bytes.extend(self.colony_count.to_le_bytes());
        for colony in &self.colonies {
            bytes.push(colony.nation);
            bytes.push(colony.population as u8);
            bytes.extend(colony.specialties);
        }
        bytes.extend(self.unit_count.to_le_bytes());
        for unit in &self.units {
            bytes.extend([unit.owner_and_flags, unit.kind, unit.specialty as u8]);
        }
        bytes
    }
}

/// Sets the game up as the oracle's score runner does for `case`.
fn set_up_score(game: &mut Game, case: &ScoreCase) {
    use colonization_rules::colony::{NATION_OFFSET, POPULATION_OFFSET, SPECIALTIES_OFFSET};
    use colonization_rules::nation::{
        FATHER_BITS_OFFSET, GOLD_OFFSET, LEADER_NAME_OFFSET, VILLAGES_BURNED_OFFSET,
    };
    use colonization_rules::record::write_i32;
    use colonization_rules::unit::{UnitKind, OWNER_AND_FLAGS_OFFSET, SPECIALTY_OFFSET};
    const HEADER_YEAR_OFFSET: usize = 10;
    const HEADER_SEASON_OFFSET: usize = 12;
    const HEADER_PLAYER_NATION_OFFSET: usize = 24;
    const HEADER_UNIT_COUNT_OFFSET: usize = 28;
    const HEADER_COLONY_COUNT_OFFSET: usize = 30;
    const HEADER_DIFFICULTY_OFFSET: usize = 38;
    const HEADER_DECLARATION_OFFSET: usize = 39;
    const HEADER_REBEL_SENTIMENT_OFFSET: usize = 80;
    const HEADER_MOTHER_COUNTRY_OFFSET: usize = 82;

    let [nation, game_flags, level_and_season, year, rebel_share, mother_country] =
        case.drawn.numbers;
    name_the_fathers(game);
    number_the_misc_words(game);
    for (word, level) in game.difficulty_words.iter_mut().zip(0i16..) {
        *word = SCORE_DIFFICULTY_WORDS + level;
    }
    game.data_words.seasons = [SCORE_SEASON_WORDS, SCORE_SEASON_WORDS + 1];
    game.goods_name_words[18] = SCORE_BELLS_WORD;
    game.data_tables.colour_table[0] = SCORE_COLOUR;
    for power in 0..4 {
        game.nation_adjectives[power] = SCORE_ADJECTIVES + power as i16;
        let leader = &mut game.nation_texts[power].0;
        leader.fill(0);
        leader[LEADER_NAME_OFFSET..][..7].copy_from_slice(b"Leader0");
        leader[LEADER_NAME_OFFSET + 6] += power as u8;
        game.nations[power].0.fill(0);
        game.nations[power].0[0] = case.power_flags[power];
    }
    for (kind, (record, jobs)) in game
        .unit_types
        .iter_mut()
        .zip(game.unit_type_jobs.iter_mut())
        .enumerate()
    {
        record.0[colonization_rules::unit_type::ICON_OFFSET] = SCORE_UNIT_PICTURES + kind as u8;
        jobs.0[0] = SCORE_UNIT_JOBS.get(kind).copied().unwrap_or(-1) as u8;
    }
    let header = &mut game.header.0;
    write_i16(header, HEADER_PLAYER_NATION_OFFSET, nation);
    write_i16(header, HEADER_GAME_FLAGS_OFFSET, game_flags);
    header[HEADER_DIFFICULTY_OFFSET] = level_and_season as u8;
    write_i16(header, HEADER_SEASON_OFFSET, level_and_season >> 8);
    write_i16(header, HEADER_YEAR_OFFSET, year);
    write_i16(header, HEADER_REBEL_SENTIMENT_OFFSET, rebel_share);
    write_i16(header, HEADER_MOTHER_COUNTRY_OFFSET, mother_country);
    header[HEADER_DECLARATION_OFFSET] = case.declaration[0] as u8;
    header[HEADER_DECLARATION_OFFSET + 1] = case.declaration[1] as u8;
    write_i16(header, HEADER_COLONY_COUNT_OFFSET, case.colony_count);
    write_i16(header, HEADER_UNIT_COUNT_OFFSET, case.unit_count);
    let record = &mut game.nations[nation as usize].0;
    record[FATHER_BITS_OFFSET..][..4].copy_from_slice(&case.father_bits);
    write_i32(record, GOLD_OFFSET, case.gold);
    record[VILLAGES_BURNED_OFFSET] = case.villages_burned;
    write_i16(record, colonization_rules::nation::BELLS_OFFSET, case.bells);
    for (record, given) in game.colonies.iter_mut().zip(&case.colonies) {
        record.0.fill(0);
        record.0[NATION_OFFSET] = given.nation;
        record.0[POPULATION_OFFSET] = given.population as u8;
        record.0[SPECIALTIES_OFFSET..][..SCORE_PEOPLE].copy_from_slice(&given.specialties);
    }
    for (record, given) in game.units.records.iter_mut().zip(&case.units) {
        record.0.fill(0);
        record.0[OWNER_AND_FLAGS_OFFSET] = given.owner_and_flags;
        record.set_kind(UnitKind(given.kind));
        record.0[SPECIALTY_OFFSET] = given.specialty as u8;
    }
}

/// Each power; independence declared, the intervention declared, the revolution won and the
/// game scored, alone and together; the page drawn and not; every level, both seasons;
/// rebels' shares of none, some and all; independence declared early, late and after 1780;
/// other powers independent or not; fathers none, a line's worth and more; gold under,
/// at and over a thousand and below nought; villages burned none, one and many; bells
/// under, at and over a hundred and past the most that count; colonies of every power with
/// people of every kind of speciality, and units of every kind with a job and some
/// without, owned by each power, of colonists trained for their equipment and not; a third
/// line of fathers' names at the lowest line written and just below it.
///
/// Left out: amounts whose score would not fit 16 bits, and games where a unit is scored
/// before any colonist, whose speciality the original never sets (B90): the first colony
/// is always the player's and has people.
#[test]
fn report_win_score_matches_the_original() {
    const INDEPENDENCE: i16 = 0x0001;
    const INTERVENTION: i16 = 0x0002;
    const REVOLUTION_WON: i16 = 0x0008;
    const SCORED: i16 = 0x0010;
    const GAME_FLAGS: [i16; 9] = [
        0,
        INDEPENDENCE,
        INDEPENDENCE | INTERVENTION,
        INTERVENTION,
        INDEPENDENCE | INTERVENTION | REVOLUTION_WON,
        REVOLUTION_WON,
        SCORED,
        SCORED | REVOLUTION_WON,
        INDEPENDENCE | 0x2000,
    ];
    const YEARS: [i16; 3] = [1492, 1600, 1777];
    const REBEL_SHARES: [i16; 4] = [0, 1, 55, 100];
    const DECLARATIONS: [[i8; 2]; 5] = [[17, 40], [17, 80], [17, 99], [0, 0], [18, 5]];
    const POWER_FLAGS: [u8; 3] = [0, 4, 0x14];
    const FATHER_BITS: [[u8; 4]; 4] = [
        [0, 0, 0, 0],
        [0x0f, 0, 0, 0],
        [0xff, 0x7f, 0x22, 0x01],
        [0, 0, 0, 0x01],
    ];
    const GOLD: [i32; 6] = [0, 999, 1000, 54_321, -5000, 9_999_999];
    const VILLAGES_BURNED: [u8; 4] = [0, 1, 7, 200];
    const BELLS: [i16; 6] = [0, 99, 100, 2550, 20000, -300];
    const POPULATIONS: [i8; 5] = [0, 1, 2, 4, -1];
    const SPECIALTIES: [u8; 12] = [0, 5, 19, 20, 21, 22, 24, 25, 26, 27, 28, 17];
    const UNIT_KINDS: [u8; 8] = [0, 1, 2, 3, 4, 5, 11, 13];
    /// The font height at which the third line of fathers' names is the lowest written.
    const FATHER_LINE_REACHING_THE_LOWEST: i16 = 70;

    let mut dice = Dice(0x5c0e);
    let mut cases = Vec::new();
    let [plain, other] = drawn_windows();
    for window in [plain, other] {
        for game_flags in GAME_FLAGS {
            for draw in [0, 1] {
                for _ in 0..16 {
                    let pick = |dice: &mut Dice, choices: &[i16]| {
                        choices[dice.roll(choices.len() as u32) as usize]
                    };
                    let level_and_season = dice.roll(5) as i16 | (dice.roll(2) as i16) << 8;
                    let numbers = [
                        dice.roll(4) as i16,
                        game_flags,
                        level_and_season,
                        pick(&mut dice, &YEARS),
                        pick(&mut dice, &REBEL_SHARES),
                        dice.roll(4) as i16,
                    ];
                    let mut roll_of = |choices: usize| dice.roll(choices as u32) as usize;
                    let mut colonies: [ScoreColony; SCORE_COLONIES] =
                        std::array::from_fn(|_| ScoreColony {
                            nation: roll_of(4) as u8,
                            population: POPULATIONS[roll_of(POPULATIONS.len())],
                            specialties: std::array::from_fn(|_| {
                                SPECIALTIES[roll_of(SPECIALTIES.len())]
                            }),
                        });
                    let units = std::array::from_fn(|_| ScoreUnit {
                        owner_and_flags: (roll_of(4) | roll_of(2) << 4) as u8,
                        kind: UNIT_KINDS[roll_of(UNIT_KINDS.len())],
                        specialty: SPECIALTIES[roll_of(SPECIALTIES.len())] as i8,
                    });
                    colonies[0].nation = numbers[0] as u8;
                    colonies[0].population = 1 + roll_of(SCORE_PEOPLE) as i8;
                    cases.push(ScoreCase {
                        drawn: DrawnCase { numbers, ..window },
                        declaration: DECLARATIONS[roll_of(DECLARATIONS.len())],
                        draw,
                        power_flags: std::array::from_fn(|_| POWER_FLAGS[roll_of(3)]),
                        father_bits: FATHER_BITS[roll_of(4)],
                        gold: GOLD[roll_of(GOLD.len())],
                        villages_burned: VILLAGES_BURNED[roll_of(VILLAGES_BURNED.len())],
                        bells: BELLS[roll_of(BELLS.len())],
                        colony_count: 1 + roll_of(SCORE_COLONIES) as i16,
                        colonies,
                        unit_count: [0, 3, SCORE_UNITS][roll_of(3)] as i16,
                        units,
                    });
                }
            }
        }
    }
    for font_height in [
        FATHER_LINE_REACHING_THE_LOWEST,
        FATHER_LINE_REACHING_THE_LOWEST + 1,
    ] {
        for nation in 0..4 {
            let player_colony = ScoreColony {
                nation: nation as u8,
                population: 1,
                specialties: [0; SCORE_PEOPLE],
            };
            let no_unit = ScoreUnit {
                owner_and_flags: 0,
                kind: 0,
                specialty: 0,
            };
            cases.push(ScoreCase {
                drawn: DrawnCase {
                    numbers: [nation, 0, 0, YEARS[0], 0, 0],
                    font_height,
                    ..plain
                },
                declaration: DECLARATIONS[0],
                draw: 1,
                power_flags: [0; 4],
                father_bits: FATHER_BITS[2],
                gold: 0,
                villages_burned: 0,
                bells: 0,
                colony_count: 1,
                colonies: [player_colony; SCORE_COLONIES],
                unit_count: 0,
                units: [no_unit; SCORE_UNITS],
            });
        }
    }
    assert_drawn_with_more_as_the_original("ReportWin_Score", &cases, |case, game, system| {
        set_up_score(game, case);
        let mut window = ReportWindowParts {
            child: child_window_of_all_bytes(0).0,
            close_button: filled_image_button(0),
            report: ReportWindow::default(),
        };
        window.child.window.port = case.drawn.port();
        window.child.frame = case.drawn.frame();
        let score = report_win_score(game, system, &window, case.draw);
        ([score, game.icon_grid.y], Vec::new())
    });
}

/// A veteran soldier scored before any colonist is scored as speciality nought (B90): 4
/// points. A soldier whose colonist is an indentured servant is scored by its own
/// speciality: 1 point. A free colonist after it is scored by that servant's: 1 point.
#[test]
fn a_unit_scored_before_any_colonist_counts_as_a_specialist() {
    const SOLDIERS: u8 = 1;
    const COLONISTS: u8 = 0;
    const VETERAN_SOLDIER: i8 = 21;
    const INDENTURED_SERVANT: i8 = 25;
    const FREE_COLONIST: i8 = 19;
    let no_colony = ScoreColony {
        nation: 1,
        population: 0,
        specialties: [0; SCORE_PEOPLE],
    };
    let unit = |kind, specialty| ScoreUnit {
        owner_and_flags: 0,
        kind,
        specialty,
    };
    let case = ScoreCase {
        drawn: DrawnCase::PLAIN,
        declaration: [17, 80],
        draw: 0,
        power_flags: [0; 4],
        father_bits: [0; 4],
        gold: 0,
        villages_burned: 0,
        bells: 0,
        colony_count: 0,
        colonies: [no_colony; SCORE_COLONIES],
        unit_count: 3,
        units: [
            unit(SOLDIERS, VETERAN_SOLDIER),
            unit(SOLDIERS, INDENTURED_SERVANT),
            unit(COLONISTS, FREE_COLONIST),
            unit(SOLDIERS, VETERAN_SOLDIER),
            unit(SOLDIERS, VETERAN_SOLDIER),
            unit(SOLDIERS, VETERAN_SOLDIER),
        ],
    };
    let mut game = case.drawn.game();
    let mut system = case.drawn.system();
    set_up_score(&mut game, &case);
    let window = ReportWindowParts {
        child: child_window_of_all_bytes(0).0,
        close_button: filled_image_button(0),
        report: ReportWindow::default(),
    };
    assert_eq!(
        report_win_score(&mut game, &mut system, &window, case.draw),
        6
    );
}

/// Matches `oracle/groups/window_system.c`: whether a button was made, then what it holds,
/// or noughts where none was made; of its action, whether it is `action`.
fn made_report_button_answer(
    controls: &Controls,
    dialog: &DialogWindow,
    made: Option<FarPointer>,
    action: Handler,
) -> Vec<u8> {
    const MADE_CLOSE_BUTTON_NUMBERS: usize = 16;

    let Some(address) = made else {
        return vec![0; 2 * (1 + MADE_CLOSE_BUTTON_NUMBERS)];
    };
    let control = controls.get(address).expect("the made button is kept");
    let button = controls.new_button(address, "the check");
    let Rect {
        left,
        top,
        right,
        bottom,
    } = control.area;
    let numbers = [
        1,
        control.kind,
        control.id,
        i16::from(control.window == REPORT_WINDOW_DIALOG),
        left,
        top,
        right,
        bottom,
        control.system_window,
        i16::from(dialog.first_control == address),
        i16::from(control.next == FarPointer::NONE),
        i16::from(control.initial_focus),
        i16::from(control.hotkey),
        control.hotkey_position,
        button.enabled,
        i16::from(button.action == action),
        button.color,
    ];
    numbers.into_iter().flat_map(i16::to_le_bytes).collect()
}

/// A colony as a case gives it: its column, row, owner, status, population, fortification
/// bits and the population each power last saw.
#[derive(Clone, Copy)]
struct GivenColony([u8; 10]);

/// The colonies drawn over a map, and the sites of that map.
struct ColoniesCase {
    drawn: DrawnCase,
    colonies: [GivenColony; COLONY_SLOTS],
    sites: [u8; COLONY_MAP_SQUARES],
}

impl DrawnCaseWithMore for ColoniesCase {
    fn drawn(&self) -> &DrawnCase {
        &self.drawn
    }

    fn more_input(&self) -> Vec<u8> {
        let mut bytes: Vec<u8> = self.colonies.iter().flat_map(|colony| colony.0).collect();
        bytes.extend(self.sites);
        bytes
    }
}

fn set_up_drawn_colonies(case: &ColoniesCase, game: &mut Game) {
    use colonization_rules::colony::*;

    for (slot, given) in case.colonies.iter().enumerate() {
        let [column, row, owner, status, population, fortifications, seen @ ..] = given.0;
        let colony = &mut game.colonies[slot].0;
        colony.fill(0);
        colony[NAME_OFFSET..][..SLOT_NAMES[slot].len()].copy_from_slice(SLOT_NAMES[slot]);
        colony[X_OFFSET] = column;
        colony[Y_OFFSET] = row;
        colony[NATION_OFFSET] = owner;
        colony[STATUS_OFFSET] = status;
        colony[POPULATION_OFFSET] = population;
        colony[BUILDING_BITS_OFFSET] = fortifications;
        colony[POPULATION_SEEN_OFFSET..][..4].copy_from_slice(&seen);
    }
    game.map_size = MapSize {
        width: COLONY_MAP_COLUMNS,
        height: COLONY_MAP_ROWS,
    };
    game.map.sites = case.sites.to_vec();
    let (numbers, more) = (case.drawn.numbers, case.drawn.more);
    let header = &mut game.header.0;
    for (offset, value) in [
        (HEADER_COLONY_COUNT_OFFSET, numbers[0]),
        (HEADER_VIEW_NATION_OFFSET, more[6]),
        (HEADER_REVEAL_ALL_OFFSET, more[7]),
    ] {
        header[offset..][..2].copy_from_slice(&value.to_le_bytes());
    }
    game.map_window.map.zoom = numbers[5];
    let view = &mut game.view;
    [
        view.first_column,
        view.last_column,
        view.first_row,
        view.last_row,
    ] = [more[0], more[1], more[2], more[3]];
    [view.square_width, view.square_height] = [more[4], more[5]];
    game.map_zoom = more[8];
    game.text_color = more[9] as u8;
    game.map_drawing.port = Port {
        window: MAP_PORT_SURFACE,
        ..Port::default()
    };
}

fn weighted_populations_seen(game: &Game) -> i16 {
    use colonization_rules::colony::POPULATION_SEEN_OFFSET;

    let mut sum: u16 = 0;
    for (slot, colony) in game.colonies.iter().take(COLONY_SLOTS).enumerate() {
        let seen = &colony.0[POPULATION_SEEN_OFFSET..][..4];
        for (nation, population) in seen.iter().enumerate() {
            let place = (slot * 4 + nation + 1) as u16;
            sum = sum.wrapping_add(u16::from(*population).wrapping_mul(place));
        }
    }
    sum as i16
}

/// Colonies on squares in and out of the view and the map, owned by the viewer and by
/// others, seen and not, over views and parts of the map that cross.
fn colonies_cases() -> Vec<ColoniesCase> {
    const CASES_EACH: usize = 1500;

    let mut dice = Dice(0xc010);
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for _ in 0..CASES_EACH {
            let colonies = [(); COLONY_SLOTS].map(|_| {
                let seen = [(); 4].map(|_| dice.pick(&[0, 0, 2, 0xff]));
                GivenColony([
                    dice.roll(8) as u8,
                    dice.roll(8) as u8,
                    dice.roll(5) as u8,
                    dice.pick(&[0, 4, 6]),
                    dice.pick(&[1, 5, 0xff]),
                    dice.pick(&[0, 1, 3, 7]),
                    seen[0],
                    seen[1],
                    seen[2],
                    seen[3],
                ])
            });
            let sites = std::array::from_fn(|_| dice.roll(0x100) as u8);
            let numbers = [
                dice.roll(COLONY_SLOTS as u32 + 1) as i16,
                dice.roll(9) as i16 - 2,
                dice.roll(9) as i16 - 2,
                dice.roll(10) as i16 - 1,
                dice.roll(10) as i16 - 1,
                dice.pick(&[-5, -4, -2, 0, 1, 2, 4, 5]),
            ];
            let first_column = dice.roll(6) as i16 - 1;
            let first_row = dice.roll(6) as i16 - 1;
            let more = [
                first_column,
                first_column + dice.roll(6) as i16 - 1,
                first_row,
                first_row + dice.roll(6) as i16 - 1,
                dice.pick(&[16, 8, 32, 7]),
                dice.pick(&[16, 8, -3]),
                dice.roll(5) as i16,
                dice.pick(&[0, 0, 0, 1]),
                dice.pick(&[0, 1, 3, 16]),
                dice.roll(0x100) as i16,
            ];
            cases.push(ColoniesCase {
                drawn: DrawnCase {
                    numbers,
                    more,
                    ..window
                },
                colonies,
                sites,
            });
        }
    }
    cases
}

/// Viewers are the four powers and one past them, whose sight of a colony past the four
/// powers' entries is the next field's byte.
#[test]
fn draw_colonies_matches_the_original() {
    assert_drawn_with_more_as_the_original(
        "DrawColonies",
        &colonies_cases(),
        |case, game, system| {
            set_up_drawn_colonies(case, game);
            draw_colonies(game, system, &case.drawn.port());
            ([weighted_populations_seen(game), 0], Vec::new())
        },
    );
}

#[test]
fn draw_colonies_region_matches_the_original() {
    let draw = |case: &ColoniesCase, game: &mut Game, system: &mut NotingSystem| {
        set_up_drawn_colonies(case, game);
        let [_, first_column, first_row, columns, rows, _] = case.drawn.numbers;
        draw_colonies_region(game, system, first_column, first_row, columns, rows);
        ([weighted_populations_seen(game), 0], Vec::new())
    };
    assert_drawn_with_more_as_the_original("DrawColoniesRegion", &colonies_cases(), draw);
}

#[test]
fn draw_colonies_view_matches_the_original() {
    let draw = |case: &ColoniesCase, game: &mut Game, system: &mut NotingSystem| {
        set_up_drawn_colonies(case, game);
        [game.view.columns, game.view.rows] = [case.drawn.numbers[3], case.drawn.numbers[4]];
        draw_colonies_view(game, system);
        ([weighted_populations_seen(game), 0], Vec::new())
    };
    assert_drawn_with_more_as_the_original("draw_colonies_view", &colonies_cases(), draw);
}

/// Matches `oracle/groups/window_system.c`.
const CAPTIONS: [&[u8]; 4] = [
    b"",
    b"Area Map",
    b"Colony of Jamestown",
    b"A caption of 127 bytes, the most a child window keeps with the zero byte that ends it, \
stands in for the longest the game sets.",
];

type SetCaption = fn(&Game, &mut NotingSystem, TitledWindow, &[u8]);

fn draw_caption_case(
    set_caption: SetCaption,
    case: &DrawnCase,
    game: &mut Game,
    system: &mut NotingSystem,
) -> [i16; 2] {
    let (port, child, mut title) = put_title_bar_case_into(game, system, case);
    let window = TitledWindow {
        port: &port,
        screen: &case.screen(),
        child: &child,
        title: &mut title,
    };
    set_caption(game, system, window, CAPTIONS[case.numbers[4] as usize]);
    let weighted_title = title.iter().zip(1u16..).fold(0u16, |sum, (byte, place)| {
        sum.wrapping_add(u16::from(*byte).wrapping_mul(place))
    });
    [weighted_title as i16, 0]
}

/// Every caption over every title, on bars that are drawn and bars that are not.
fn caption_cases() -> Vec<DrawnCase> {
    let mut dice = Dice(0xca97);
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for port_width in [640, 333, 0] {
            for height in [0, 200] {
                for title in 0..TITLE_BAR_TITLES.len() as i16 {
                    for caption in 0..CAPTIONS.len() as i16 {
                        let tiles = (dice.pick(&[10, 16, 32]), dice.pick(&[15, 16]));
                        let scale = dice.pick(&[(1, 1), (3, 4)]);
                        cases.push(DrawnCase {
                            port_width,
                            numbers: [height, tiles.0, tiles.1, title, caption, 0],
                            more: [0, 0, 640, 480, scale.0, scale.1, 0, 0, 0, 0],
                            ..window
                        });
                    }
                }
            }
        }
    }
    cases
}

#[test]
fn win_set_caption_1048_d48b_matches_the_original() {
    assert_drawn_as_the_original(
        "win_set_caption_1048_d48b",
        &caption_cases(),
        |case, game, system| draw_caption_case(win_set_caption_1048_d48b, case, game, system),
    );
}

#[test]
fn set_window_caption_matches_the_original() {
    assert_drawn_as_the_original(
        "set_window_caption",
        &caption_cases(),
        |case, game, system| draw_caption_case(set_window_caption, case, game, system),
    );
}

#[test]
fn win_set_caption_1008_cf0f_matches_the_original() {
    assert_drawn_as_the_original(
        "win_set_caption_1008_cf0f",
        &caption_cases(),
        |case, game, system| draw_caption_case(win_set_caption_1008_cf0f, case, game, system),
    );
}

#[test]
fn game_win_set_text_1010_e756_matches_the_original() {
    assert_drawn_as_the_original(
        "game_win_set_text_1010_e756",
        &caption_cases(),
        |case, game, system| draw_caption_case(game_win_set_text_1010_e756, case, game, system),
    );
}

#[test]
fn game_win_set_text_1038_dffc_matches_the_original() {
    assert_drawn_as_the_original(
        "game_win_set_text_1038_dffc",
        &caption_cases(),
        |case, game, system| draw_caption_case(game_win_set_text_1038_dffc, case, game, system),
    );
}

/// The map window's own title, over every title the caption cases give; the caption each
/// case names is not used.
#[test]
fn set_map_caption_area_map_matches_the_original() {
    assert_drawn_as_the_original(
        "set_map_caption_area_map",
        &caption_cases(),
        |case, game, system| {
            draw_caption_case(
                |game, system, window, _caption| set_map_caption_area_map(game, system, window),
                case,
                game,
                system,
            )
        },
    );
}

/// Matches `oracle/groups/window_system.c`.
const FIRST_HOME_PORT_TEXT: i16 = 0x10;
const FIRST_COUNTRY_TEXT: i16 = 0x14;
const FIRST_SEASON_TEXT: i16 = 0x18;
const FIRST_COLONY_TITLE_TEXT: i16 = 0x20;
const HEADER_YEAR_OFFSET: usize = 10;
const HEADER_SEASON_OFFSET: usize = 12;

type EuropeTitleRoutine = fn(&mut Game, &mut NotingSystem, TitledWindow, &EuropeWindow);

/// `EuropeWin_DrawTitle`, and the routine that calls it on the game's Europe screen.
const EUROPE_TITLE_ROUTINES: [(&str, EuropeTitleRoutine); 2] = [
    ("EuropeWin_DrawTitle", europe_win_draw_title),
    ("europe_redraw_status", europe_redraw_status),
];

fn draw_europe_title_case(
    draw_title: EuropeTitleRoutine,
    case: &DrawnCase,
    game: &mut Game,
    system: &mut NotingSystem,
) -> [i16; 2] {
    use colonization_rules::nation::{GOLD_OFFSET, TAX_OFFSET};

    let [.., message_timer, nation] = case.numbers;
    let [.., season_and_tax, year, gold_low, gold_high] = case.more;
    let words = &mut game.data_words;
    words.home_ports = std::array::from_fn(|power| FIRST_HOME_PORT_TEXT + power as i16);
    game.nation_names = std::array::from_fn(|power| FIRST_COUNTRY_TEXT + power as i16);
    words.seasons = std::array::from_fn(|season| FIRST_SEASON_TEXT + season as i16);
    words.colony_titles = std::array::from_fn(|title| FIRST_COLONY_TITLE_TEXT + title as i16);
    let header = &mut game.header.0;
    let season = low_byte(season_and_tax);
    header[HEADER_SEASON_OFFSET..][..2].copy_from_slice(&season.to_le_bytes());
    header[HEADER_YEAR_OFFSET..][..2].copy_from_slice(&year.to_le_bytes());
    let record = &mut game.nations[nation as usize].0;
    record[TAX_OFFSET] = high_byte(season_and_tax) as u8;
    record[GOLD_OFFSET..][..2].copy_from_slice(&gold_low.to_le_bytes());
    record[GOLD_OFFSET + 2..][..2].copy_from_slice(&gold_high.to_le_bytes());

    let (port, mut child, mut title) = put_title_bar_case_into(game, system, case);
    child.message_timer = message_timer;
    let window = TitledWindow {
        port: &port,
        screen: &case.screen(),
        child: &child,
        title: &mut title,
    };
    draw_title(game, system, window, &EuropeWindow { nation });
    let weighted_title = title.iter().zip(1u16..).fold(0u16, |sum, (byte, place)| {
        sum.wrapping_add(u16::from(*byte).wrapping_mul(place))
    });
    [weighted_title as i16, 0]
}

/// The four powers in both seasons, with taxes, years and gold of every size and sign the
/// title writes, on bars that show a message and bars that do not.
#[test]
fn europe_win_draw_title_matches_the_original() {
    const CASES_EACH: usize = 1500;

    let mut dice = Dice(0xe7a1);
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for _ in 0..CASES_EACH {
            let scale = dice.pick(&[(1, 1), (3, 4)]);
            let gold = dice.pick(&[0, 7, 1000, 65_535, 65_536, 999_999, -1, -70_000]);
            let numbers = [
                dice.pick(&[0, 200]),
                dice.pick(&[10, 16, 32]),
                dice.pick(&[15, 16]),
                dice.roll(TITLE_BAR_TITLES.len() as u32) as i16,
                dice.pick(&[-1, -1, -1, 0, 3]),
                dice.roll(4) as i16,
            ];
            let more = [
                0,
                0,
                640,
                480,
                scale.0,
                scale.1,
                byte_pair(
                    dice.roll(2) as i16,
                    dice.pick(&[0, 1, 9, 70, 127, -1, -128]),
                ),
                dice.pick(&[1492, 1600, 1850, 0, -5, 32_767]),
                gold as i16,
                (gold >> 16) as i16,
            ];
            cases.push(DrawnCase {
                port_width: dice.pick(&[640, 333, 0]),
                numbers,
                more,
                ..window
            });
        }
    }
    for (routine, draw_title) in EUROPE_TITLE_ROUTINES {
        assert_drawn_as_the_original(routine, &cases, |case, game, system| {
            draw_europe_title_case(draw_title, case, game, system)
        });
    }
}

/// Matches `oracle/groups/window_system.c`.
const TITLED_COLONIES: i16 = 4;
const COLONY_REQUESTED_BEFORE_THE_TITLE: i16 = -7;
const FIRST_GOODS_NAME_TEXT: i16 = 0x28;
const LOCATION_TEXT: i16 = 0x3f;
const MISC_LOCATION: usize = 63;
const PLANNING_FLAGS_OFFSET: usize = 27;
const PLANNING_COUNTS_OFFSET: usize = 140;

/// What a colony's title is made from, besides the window: as `colony_title_given` in the
/// oracle, field by field.
#[derive(Clone)]
struct ColonyTitleGiven {
    season: i16,
    year: i16,
    scout_visit: i16,
    gold: i32,
    owner: u8,
    control: u8,
    debug_mode: u8,
    planning_flags: u8,
    planning_counts: [u8; 4],
    column: u8,
    row: u8,
    region_states: [[u8; 16]; 4],
    resource_values: [u8; 14],
    terrain: [u8; COLONY_MAP_SQUARES],
    continents: [u8; COLONY_MAP_SQUARES],
}

struct ColonyTitleCase {
    drawn: DrawnCase,
    given: ColonyTitleGiven,
}

impl DrawnCaseWithMore for ColonyTitleCase {
    fn drawn(&self) -> &DrawnCase {
        &self.drawn
    }

    fn more_input(&self) -> Vec<u8> {
        let given = &self.given;
        let mut bytes = Vec::new();
        for number in [
            given.season,
            given.year,
            given.scout_visit,
            given.gold as i16,
            (given.gold >> 16) as i16,
        ] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.extend([
            given.owner,
            given.control,
            given.debug_mode,
            given.planning_flags,
        ]);
        bytes.extend(given.planning_counts);
        bytes.extend([given.column, given.row]);
        bytes.extend(given.region_states.as_flattened());
        bytes.extend(given.resource_values);
        bytes.extend(given.terrain);
        bytes.extend(given.continents);
        bytes
    }
}

fn set_up_titled_colony(case: &ColonyTitleCase, game: &mut Game) {
    use colonization_rules::colony::*;
    use colonization_rules::nation::GOLD_OFFSET;

    let given = &case.given;
    let words = &mut game.data_words;
    words.seasons = std::array::from_fn(|season| FIRST_SEASON_TEXT + season as i16);
    words.colony_titles = std::array::from_fn(|title| FIRST_COLONY_TITLE_TEXT + title as i16);
    game.goods_name_words = std::array::from_fn(|goods| FIRST_GOODS_NAME_TEXT + goods as i16);
    game.data_tables.resource_values = given.resource_values;
    game.misc_words[MISC_LOCATION] = LOCATION_TEXT;
    game.region_states = given.region_states;
    game.map_size = MapSize {
        width: COLONY_MAP_COLUMNS,
        height: COLONY_MAP_ROWS,
    };
    game.map.terrain = given.terrain.to_vec();
    game.map.continents = given.continents.to_vec();
    let owner = usize::from(given.owner);
    game.nation_texts[owner].set_control(NationControl(given.control as i8));
    game.scout_visit = given.scout_visit;
    game.debug_mode = given.debug_mode as i8;
    let header = &mut game.header.0;
    for (offset, value) in [
        (HEADER_SEASON_OFFSET, given.season),
        (HEADER_YEAR_OFFSET, given.year),
        (HEADER_COLONY_COUNT_OFFSET, TITLED_COLONIES),
    ] {
        header[offset..][..2].copy_from_slice(&value.to_le_bytes());
    }
    game.nations[owner].0[GOLD_OFFSET..][..4].copy_from_slice(&given.gold.to_le_bytes());
    let slot = case.drawn.numbers[5] as usize;
    let colony = &mut game.colonies[slot].0;
    colony.fill(0);
    colony[NAME_OFFSET..][..SLOT_NAMES[slot].len()].copy_from_slice(SLOT_NAMES[slot]);
    colony[X_OFFSET] = given.column;
    colony[Y_OFFSET] = given.row;
    colony[NATION_OFFSET] = given.owner;
    colony[PLANNING_FLAGS_OFFSET] = given.planning_flags;
    colony[PLANNING_COUNTS_OFFSET..][..4].copy_from_slice(&given.planning_counts);
}

type ColonyTitleRoutine = fn(&mut Game, &mut NotingSystem, TitledWindow, &ColonyWindow);

/// `ColonyWin_DrawTitle`, and the routine that calls it on the game's colony window.
const COLONY_TITLE_ROUTINES: [(&str, ColonyTitleRoutine); 2] = [
    ("ColonyWin_DrawTitle", colony_win_draw_title),
    ("colony_window_draw_status", colony_window_draw_status),
];

fn draw_colony_title_case(
    draw_title: ColonyTitleRoutine,
    case: &ColonyTitleCase,
    game: &mut Game,
    system: &mut NotingSystem,
) -> ([i16; 2], Vec<u8>) {
    set_up_titled_colony(case, game);
    let (port, mut child, mut title) = put_title_bar_case_into(game, system, &case.drawn);
    child.message_timer = case.drawn.numbers[4];
    let window = TitledWindow {
        port: &port,
        screen: &case.drawn.screen(),
        child: &child,
        title: &mut title,
    };
    let colony_window = ColonyWindow {
        colony: case.drawn.numbers[5],
        ..ColonyWindow::default()
    };
    game.current.colony_requested = COLONY_REQUESTED_BEFORE_THE_TITLE;
    draw_title(game, system, window, &colony_window);
    let weighted_title = title.iter().zip(1u16..).fold(0u16, |sum, (byte, place)| {
        sum.wrapping_add(u16::from(*byte).wrapping_mul(place))
    });
    (
        [weighted_title as i16, game.current.colony_requested],
        Vec::new(),
    )
}

/// Colonies of the four powers, run by people and by the computer, visited by scouts and
/// not, on land, water and the map's edge, wanting every kind of goods and none. The first
/// power's colonies stand on land inside the border: for one on water the readout reads the
/// byte before the table of states, which the port refuses.
#[test]
fn colony_win_draw_title_matches_the_original() {
    const CASES_EACH: usize = 1500;
    const OCEAN_KINDS: [u8; 2] = [25, 26];

    let mut dice = Dice(0xc7e1);
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for _ in 0..CASES_EACH {
            let scale = dice.pick(&[(1, 1), (3, 4)]);
            let owner = dice.roll(4) as u8;
            let mut terrain: [u8; COLONY_MAP_SQUARES] = std::array::from_fn(|_| {
                let kind = dice.pick(&[0, 3, 9, 25, 26, 0x1f]);
                kind | (dice.roll(8) as u8) << 5
            });
            let (mut column, mut row) = (dice.roll(8) as u8, dice.roll(8) as u8);
            if owner == 0 {
                (column, row) = (1 + dice.roll(4) as u8, 1 + dice.roll(4) as u8);
                let square = usize::from(row) * COLONY_MAP_COLUMNS as usize + usize::from(column);
                if OCEAN_KINDS.contains(&(terrain[square] & 0x1f)) {
                    terrain[square] = 0;
                }
            }
            let wanted_goods = dice.pick(&[-1, -1, 0, 5, 15, 19]) as u8;
            let given = ColonyTitleGiven {
                season: dice.roll(2) as i16,
                year: dice.pick(&[1492, 1600, 1850, 0, -5, 32_767]),
                scout_visit: dice.pick(&[0, 0, 1, 0x100]),
                gold: dice.pick(&[0, 7, 1000, 65_535, 65_536, 999_999, -1, -70_000]),
                owner,
                control: dice.pick(&[0, 1, 2]),
                debug_mode: dice.pick(&[0, 0, 1, 0x80]),
                planning_flags: dice.roll(0x100) as u8,
                planning_counts: [
                    dice.roll(0x100) as u8,
                    wanted_goods,
                    dice.roll(0x100) as u8,
                    dice.roll(0x100) as u8,
                ],
                column,
                row,
                region_states: std::array::from_fn(|_| {
                    std::array::from_fn(|_| dice.roll(0x100) as u8)
                }),
                resource_values: std::array::from_fn(|_| dice.roll(0x40) as u8),
                terrain,
                continents: std::array::from_fn(|_| dice.roll(0x100) as u8),
            };
            let numbers = [
                dice.pick(&[0, 200]),
                dice.pick(&[10, 16, 32]),
                dice.pick(&[15, 16]),
                dice.roll(TITLE_BAR_TITLES.len() as u32) as i16,
                dice.pick(&[-1, -1, -1, 0, 3]),
                dice.roll(TITLED_COLONIES as u32) as i16,
            ];
            let more = [0, 0, 640, 480, scale.0, scale.1, 0, 0, 0, 0];
            cases.push(ColonyTitleCase {
                drawn: DrawnCase {
                    port_width: dice.pick(&[640, 333, 0]),
                    numbers,
                    more,
                    ..window
                },
                given,
            });
        }
    }
    for (routine, draw_title) in COLONY_TITLE_ROUTINES {
        assert_drawn_with_more_as_the_original(routine, &cases, |case, game, system| {
            draw_colony_title_case(draw_title, case, game, system)
        });
    }
}

/// A colony the first power's computer runs, on land inside the border unless moved.
fn computer_colony_title_case() -> ColonyTitleCase {
    ColonyTitleCase {
        drawn: DrawnCase {
            numbers: [0, 16, 16, 0, -1, 0],
            more: [0, 0, 640, 480, 1, 1, 0, 0, 0, 0],
            ..DrawnCase::PLAIN
        },
        given: ColonyTitleGiven {
            season: 0,
            year: 1600,
            scout_visit: 0,
            gold: 0,
            owner: 0,
            control: 1,
            debug_mode: 0,
            planning_flags: 0,
            planning_counts: [0; 4],
            column: 2,
            row: 2,
            region_states: [[0; 16]; 4],
            resource_values: [0; 14],
            terrain: [0; COLONY_MAP_SQUARES],
            continents: [0; COLONY_MAP_SQUARES],
        },
    }
}

fn draw_refused_colony_title(case: &ColonyTitleCase) {
    let mut game = case.drawn.game();
    let mut system = case.drawn.system();
    draw_colony_title_case(colony_win_draw_title, case, &mut game, &mut system);
}

/// The original reads the last strategy's byte, before the table of states.
#[test]
#[should_panic(expected = "ColonyWin_DrawTitle reads byte -1 of a table that holds 64")]
fn the_first_powers_colony_at_sea_is_refused() {
    let mut case = computer_colony_title_case();
    case.given.column = 0;
    draw_refused_colony_title(&case);
}

#[test]
#[should_panic(expected = "ColonyWin_DrawTitle reads word -2 of a table that holds 20")]
fn goods_below_none_are_refused() {
    let mut case = computer_colony_title_case();
    case.given.planning_counts[1] = -2i8 as u8;
    draw_refused_colony_title(&case);
}

/// The original reads the words beside the four powers' for a power past them.
#[test]
#[should_panic(expected = "EuropeWin_DrawTitle reads word 4 of a table that holds 4")]
fn a_power_past_the_four_is_refused() {
    let case = DrawnCase {
        numbers: [0, 16, 16, 0, -1, 0],
        more: [0, 0, 640, 480, 1, 1, 0, 1600, 0, 0],
        ..DrawnCase::PLAIN
    };
    let mut game = case.game();
    let mut system = case.system();
    let (port, child, mut title) = put_title_bar_case_into(&mut game, &mut system, &case);
    let window = TitledWindow {
        port: &port,
        screen: &case.screen(),
        child: &ChildWindow {
            message_timer: -1,
            ..child
        },
        title: &mut title,
    };
    europe_win_draw_title(&mut game, &mut system, window, &EuropeWindow { nation: 4 });
}

#[test]
#[should_panic(
    expected = "win_set_caption_1048_d48b would write byte 128 of a line buffer that holds 128"
)]
fn a_caption_past_the_title_buffer_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    let mut system = case.system();
    let (port, child, mut title) = put_title_bar_case_into(&mut game, &mut system, &case);
    let window = TitledWindow {
        port: &port,
        screen: &case.screen(),
        child: &child,
        title: &mut title,
    };
    win_set_caption_1048_d48b(&game, &mut system, window, &[b'A'; TITLE_BYTES_OF_A_CHILD]);
}

/// A unit on the docks: the drawn case sets the unit up as for `PieceDraw`, and the rest
/// follows it.
struct LandUnitCase {
    drawn: DrawnCase,
    unit_number: i16,
    row_x: i16,
    outline: i16,
    nation: u8,
    first_goods: u8,
}

impl DrawnCaseWithMore for LandUnitCase {
    fn drawn(&self) -> &DrawnCase {
        &self.drawn
    }

    fn more_input(&self) -> Vec<u8> {
        [
            self.unit_number,
            self.row_x,
            self.outline,
            byte_pair(i16::from(self.nation), i16::from(self.first_goods)),
        ]
        .iter()
        .flat_map(|number| number.to_le_bytes())
        .collect()
    }
}

fn draw_land_unit_case(
    case: &LandUnitCase,
    game: &mut Game,
    system: &mut NotingSystem,
) -> ([i16; 2], Vec<u8>) {
    use colonization_rules::unit::CARGO_OFFSET;

    put_piece_case_into(game, system, &case.drawn);
    game.units.records[0].0[CARGO_OFFSET] = case.first_goods;
    let window = EuropeWindow {
        nation: i16::from(case.nation),
    };
    let view = EuropeView {
        port: &case.drawn.port(),
        frame: &case.drawn.frame().rect,
        window: &window,
    };
    let mut unit_number = case.unit_number;
    europe_win_draw_land_unit(
        game,
        system,
        &view,
        0,
        case.row_x,
        &mut unit_number,
        case.outline,
    );
    ([unit_number, 0], Vec::new())
}

/// Unit numbers reach both rows and past the last, and the number before the first;
/// units are ships and others, with cargo and without; outlines are drawn and not; the
/// windows' left and top edges differ, so the goods' misplaced top shows.
#[test]
fn europe_win_draw_land_unit_matches_the_original() {
    let mut dice = Dice(0x1a4d);
    let cases: Vec<LandUnitCase> = piece_cases()
        .iter()
        .map(|drawn| {
            let mut numbers = drawn.numbers;
            let kind = dice.pick(&[0, 4, 12, 13, 15, 18, 19]);
            numbers[0] = byte_pair(kind, high_byte(numbers[0]));
            numbers[4] = byte_pair(dice.pick(&[0, 1, 2, 6]), high_byte(numbers[4]));
            LandUnitCase {
                drawn: DrawnCase { numbers, ..*drawn },
                unit_number: dice.pick(&[-1, 0, 1, 2, 3, 4, 7, 8, 9, 20]),
                row_x: dice.pick(&[0, 40, 200, -3]),
                outline: dice.pick(&[-1, 0, 7, -0x8000]),
                nation: dice.roll(4) as u8,
                first_goods: dice.pick(&[0, 0x21, 0x0f, 0xf3]),
            }
        })
        .collect();
    assert_drawn_with_more_as_the_original("EuropeWin_DrawLandUnit", &cases, draw_land_unit_case);
}

/// A unit of a row of ships: the drawn case sets the unit up as for `PieceDraw`, and the
/// rest follows it.
struct TransitUnitCase {
    drawn: DrawnCase,
    ship_number: i16,
    row: ShipRow,
    outline: i16,
    nation: u8,
    first_goods: u8,
    /// The left of every row picture's area, which can be past its right.
    picture_left: i16,
}

impl DrawnCaseWithMore for TransitUnitCase {
    fn drawn(&self) -> &DrawnCase {
        &self.drawn
    }

    fn more_input(&self) -> Vec<u8> {
        [
            self.ship_number,
            self.row.lane_x,
            self.row.quarter_size_ship_count,
            self.row.full_size_gap,
            self.outline,
            byte_pair(i16::from(self.nation), i16::from(self.first_goods)),
            self.picture_left,
        ]
        .iter()
        .flat_map(|number| number.to_le_bytes())
        .collect()
    }
}

fn draw_transit_unit_case(
    case: &TransitUnitCase,
    game: &mut Game,
    system: &mut NotingSystem,
) -> ([i16; 2], Vec<u8>) {
    use colonization_rules::unit::CARGO_OFFSET;

    put_piece_case_into(game, system, &case.drawn);
    game.units.records[0].0[CARGO_OFFSET] = case.first_goods;
    for picture in game.icon_sprites.iter_mut() {
        picture.area.left = case.picture_left;
    }
    let window = EuropeWindow {
        nation: i16::from(case.nation),
    };
    let view = EuropeView {
        port: &case.drawn.port(),
        frame: &case.drawn.frame().rect,
        window: &window,
    };
    let mut ship_number = case.ship_number;
    europe_win_draw_transit_unit(
        game,
        system,
        &view,
        0,
        &case.row,
        &mut ship_number,
        case.outline,
    );
    ([ship_number, 0], Vec::new())
}

/// Ship numbers reach every row and past the last; units are ships and others, with cargo
/// and without; the gap is either side of the one that hides cargo; and pictures are as wide
/// as the drawn cases make them, or of a negative width, odd and even.
#[test]
fn europe_win_draw_transit_unit_matches_the_original() {
    let mut dice = Dice(0x7a51);
    let cases: Vec<TransitUnitCase> = piece_cases()
        .iter()
        .map(|drawn| {
            let mut numbers = drawn.numbers;
            let kind = dice.pick(&[0, 4, 13, 14, 15, 16, 17, 18, 19]);
            numbers[0] = byte_pair(kind, high_byte(numbers[0]));
            numbers[4] = byte_pair(dice.pick(&[0, 1, 2, 6]), high_byte(numbers[4]));
            TransitUnitCase {
                drawn: DrawnCase { numbers, ..*drawn },
                ship_number: dice.pick(&[0, 1, 3, 4, 5, 11, 12, 13, 15, 16, 20]),
                row: ShipRow {
                    lane_x: dice.pick(&[0, 40, 200, -3]),
                    quarter_size_ship_count: dice.pick(&[0, 2, 4]),
                    full_size_gap: dice.pick(&[-1, 0, 1, 2, 3, 6]),
                },
                outline: dice.pick(&[-1, 0, 7, -0x8000]),
                nation: dice.roll(4) as u8,
                first_goods: dice.pick(&[0, 0x21, 0x0f, 0xf3]),
                picture_left: dice.pick(&[0, 0, 15, 20]),
            }
        })
        .collect();
    assert_drawn_with_more_as_the_original(
        "EuropeWin_DrawTransitUnit",
        &cases,
        draw_transit_unit_case,
    );
}

/// The mouse on the map window: where it is, and what the map, the game and the system
/// are like.
#[derive(Clone, Copy)]
struct MapMouse {
    point: (i16, i16),
    map_area: Rect,
    zoom: i16,
    first_square: (i16, i16),
    view_mode: i16,
    selected_unit: i16,
    unit_square: (u8, u8),
    menu_handle: i16,
    is_button_down: bool,
    pointer: MapPointer,
    pointer_state: i16,
    is_press_on_selected_unit: bool,
    is_busy: bool,
    is_event_handled: bool,
}

/// The handle of the first of the game's pointers in `oracle/groups/window_system.c`.
const FIRST_POINTER_HANDLE: i16 = 0x3c0;

impl MapMouse {
    fn case_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for number in [
            self.point.0,
            self.point.1,
            self.map_area.left,
            self.map_area.top,
            self.map_area.right,
            self.map_area.bottom,
            self.zoom,
            self.first_square.0,
            self.first_square.1,
            self.view_mode,
            self.selected_unit,
        ] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.extend([self.unit_square.0, self.unit_square.1]);
        for number in [
            self.menu_handle,
            i16::from(self.is_button_down),
            self.pointer.drag,
            i16::from(self.pointer.is_left_button_held),
            self.pointer_state,
            i16::from(self.is_press_on_selected_unit),
        ] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.push(u8::from(self.is_busy));
        bytes.push(u8::from(self.is_event_handled));
        bytes
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        game.view.first_column = self.first_square.0;
        game.view.first_row = self.first_square.1;
        game.header.set_view_mode(self.view_mode);
        game.header.set_selected_unit(self.selected_unit);
        game.units.records[self.selected_unit as usize]
            .set_position(self.unit_square.0, self.unit_square.1);
        for (number, cursor) in game.cursors.iter_mut().enumerate() {
            cursor.handle = FIRST_POINTER_HANDLE + number as i16;
        }
        game.map_pointer_state = self.pointer_state;
        game.is_press_on_selected_unit = self.is_press_on_selected_unit;
        game.is_map_right_click_handled = self.is_busy;
        game.is_map_left_press_handled = self.is_busy;
        game.event_window = if self.is_event_handled {
            WINDOW_OF_THE_EVENT
        } else {
            WindowRef::NONE
        };
        game
    }

    fn system(&self) -> NotingSystem {
        NotingSystem {
            answer: u32::from(self.is_button_down),
            ..quiet_system()
        }
    }

    /// The square under the point, and which part of it.
    fn square(&self) -> PointedSquare {
        let mut view = Game::blank().view;
        view.first_column = self.first_square.0;
        view.first_row = self.first_square.1;
        map_win_win_pos2_map_pos(
            &self.map_window(),
            &view,
            self.point.0.wrapping_sub(self.map_area.left),
            self.point.1.wrapping_sub(self.map_area.top),
        )
    }

    fn map_window(&self) -> MapWindow {
        MapWindow {
            zoom: self.zoom,
            ..MapWindow::default()
        }
    }
}

type MapMouseRoutine = fn(&mut Game, &mut NotingSystem, &MapClickParts, &mut MapPointer, i16, i16);

const MAP_MOUSE_ROUTINES: [(&str, MapMouseRoutine); 3] = [
    ("MapWin_RightMouseClick", |game, system, parts, _, x, y| {
        map_win_right_mouse_click(game, system, parts, x, y)
    }),
    ("MapWin_LeftMouseDown", map_win_left_mouse_down),
    ("MapWin_TrackMouse", map_win_track_mouse),
];

/// Points on each edge of the map's area and inside it, the middle of a square among them,
/// and just outside each edge; at three zooms and two first squares; in three view modes;
/// with the selected unit on the square under the point, a column after it or a row after
/// it; with a right click or a press already handled or not. Each with the button down or
/// up, each drag, the button held or not, the pointer shown for the square's part, the
/// arrow, the one for sending a unit or another, and a press on the selected unit or not.
/// The cases with no event handled are only for routines that read no window then.
///
/// Left out: no unit selected, where the original reads before the unit table (B81) and
/// the oracle's tables are not laid out as the original's are. That read is checked on its
/// own.
fn map_mice(with_no_event_handled: bool) -> Vec<MapMouse> {
    const MAP_AREA: Rect = Rect {
        left: 10,
        top: 32,
        right: 505,
        bottom: 410,
    };
    const POINTS: [(i16, i16); 10] = [
        (10, 32),
        (505, 410),
        (200, 100),
        (77, 333),
        (26, 48),
        (58, 80),
        (9, 100),
        (506, 100),
        (100, 31),
        (100, 411),
    ];
    const ZOOMS: [i16; 3] = [0, -4, 8];
    const FIRST_SQUARES: [(i16, i16); 2] = [(0, 0), (17, 140)];
    const VIEW_MODES: [i16; 3] = [0, 1, -1];
    const UNIT_OFFSETS: [(i16, i16); 3] = [(0, 0), (1, 0), (0, 1)];
    const SELECTED_UNITS: [i16; 3] = [0, 7, UNIT_TABLE_CAPACITY as i16 - 1];
    const MENU_HANDLES: [i16; 2] = [0x31, 0x2c0];
    const DRAGS: [i16; 4] = [PLAIN_CLICK, SEND_TO_SQUARE, 0, 3];
    const OTHER_POINTER_STATES: [i16; 4] = [0, 0x80, 0x1f4, 0x1fe];
    const POINTING_AT_UNIT_PART: i16 = 0x1fe;

    let mut dice = Dice(0x3a91);
    let mut mice = Vec::new();
    for point in POINTS {
        for zoom in ZOOMS {
            for first_square in FIRST_SQUARES {
                for view_mode in VIEW_MODES {
                    for unit_offset in UNIT_OFFSETS {
                        for is_busy in [false, true] {
                            let mut mouse = MapMouse {
                                point,
                                map_area: MAP_AREA,
                                zoom,
                                first_square,
                                view_mode,
                                selected_unit: dice.pick(&SELECTED_UNITS),
                                unit_square: (0, 0),
                                menu_handle: dice.pick(&MENU_HANDLES),
                                is_button_down: dice.one_in(2),
                                pointer: MapPointer {
                                    drag: dice.pick(&DRAGS),
                                    is_left_button_held: dice.one_in(2),
                                },
                                pointer_state: 0,
                                is_press_on_selected_unit: dice.one_in(2),
                                is_busy,
                                is_event_handled: true,
                            };
                            let square = mouse.square();
                            mouse.unit_square = (
                                square.column.wrapping_add(unit_offset.0) as u8,
                                square.row.wrapping_add(unit_offset.1) as u8,
                            );
                            mouse.pointer_state = if dice.one_in(3) {
                                POINTING_AT_UNIT_PART + square.part
                            } else {
                                dice.pick(&OTHER_POINTER_STATES)
                            };
                            mice.push(mouse);
                            if with_no_event_handled && view_mode != 1 {
                                mice.push(MapMouse {
                                    is_event_handled: false,
                                    ..mouse
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    mice
}

fn move_mouse(
    routine: MapMouseRoutine,
    game: &mut Game,
    system: &mut NotingSystem,
    chained: &ChainedWindow,
    mouse: &MapMouse,
) -> MapPointer {
    let mut pointer = mouse.pointer;
    let parts = MapClickParts {
        map_area: &mouse.map_area,
        map_window: &mouse.map_window(),
        controls: &chained.controls,
        screen: &chained.screen,
        dialog: &chained.dialog,
        menu_owner: &Menu {
            handle: mouse.menu_handle,
        },
    };
    routine(
        game,
        system,
        &parts,
        &mut pointer,
        mouse.point.0,
        mouse.point.1,
    );
    pointer
}

/// Every few chains of controls are enough for the window the map's routines give the
/// keyboard to.
const CHAINED_WINDOW_STEP: usize = 7;

#[test]
fn each_routine_of_the_mouse_on_the_map_matches_the_original() {
    let chained_windows = every_chained_window();
    for (routine, ported_routine) in MAP_MOUSE_ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        let mut windows = chained_windows.iter().step_by(CHAINED_WINDOW_STEP).cycle();
        for mouse in map_mice(routine == "MapWin_TrackMouse") {
            let chained = windows.next().expect("the windows are cycled");
            oracle_input.extend(&chained.case_bytes);
            oracle_input.extend(mouse.case_bytes());
            let mut game = mouse.game();
            let mut system = mouse.system();
            let pointer = move_mouse(ported_routine, &mut game, &mut system, chained, &mouse);
            ported_results.extend(system_answer_of(&chained.screen, &system));
            for number in [
                i16::from(game.is_map_right_click_handled),
                i16::from(game.is_map_left_press_handled),
                pointer.drag,
                i16::from(pointer.is_left_button_held),
                game.map_pointer_state,
                i16::from(game.is_press_on_selected_unit),
            ] {
                ported_results.extend(number.to_le_bytes());
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

fn mouse_with_no_event_handled(view_mode: i16) -> MapMouse {
    let mouse = map_mice(false)
        .into_iter()
        .find(|mouse| mouse.view_mode == view_mode && !mouse.is_busy)
        .expect("each view mode has cases");
    MapMouse {
        is_event_handled: false,
        ..mouse
    }
}

fn move_mouse_with_no_event_handled(routine: MapMouseRoutine, view_mode: i16) {
    let mouse = mouse_with_no_event_handled(view_mode);
    let chained = &every_chained_window()[0];
    move_mouse(
        routine,
        &mut mouse.game(),
        &mut mouse.system(),
        chained,
        &mouse,
    );
}

#[test]
#[should_panic(expected = "MapWin_RightMouseClick reads the window whose event is handled")]
fn map_win_right_mouse_click_refuses_to_run_with_no_event_handled() {
    move_mouse_with_no_event_handled(MAP_MOUSE_ROUTINES[0].1, 0);
}

#[test]
#[should_panic(expected = "MapWin_LeftMouseDown reads the window whose event is handled")]
fn map_win_left_mouse_down_refuses_to_run_with_no_event_handled() {
    move_mouse_with_no_event_handled(map_win_left_mouse_down, 0);
}

#[test]
#[should_panic(expected = "MapWin_TrackMouse reads the window whose event is handled")]
fn map_win_track_mouse_refuses_to_look_over_the_map_with_no_event_handled() {
    move_mouse_with_no_event_handled(map_win_track_mouse, 1);
}

/// B81: with no unit selected, the square of the record before the unit table is that of
/// the last colony's stock of cigars, low byte first.
#[test]
fn a_press_with_no_unit_selected_reads_the_last_colonys_cigars_as_the_units_square() {
    const LAST_COLONY_CIGARS: usize = STOCK_OFFSET + 2 * 10;

    let mouse = map_mice(false)
        .into_iter()
        .find(|mouse| in_rect(&mouse.map_area, mouse.point.0, mouse.point.1) && !mouse.is_busy)
        .expect("some points are on the map");
    let square = mouse.square();
    let chained = &every_chained_window()[0];
    for (cigars, is_on_square) in [
        ([square.column as u8, square.row as u8], true),
        (
            [square.column as u8, square.row.wrapping_add(1) as u8],
            false,
        ),
        (
            [square.column.wrapping_add(1) as u8, square.row as u8],
            false,
        ),
    ] {
        let mut game = mouse.game();
        game.header.set_selected_unit(-1);
        let last_colony = game
            .colonies
            .last_mut()
            .expect("the colonies' table is not empty");
        last_colony.0[LAST_COLONY_CIGARS..LAST_COLONY_CIGARS + 2].copy_from_slice(&cigars);
        move_mouse(
            map_win_left_mouse_down,
            &mut game,
            &mut mouse.system(),
            chained,
            &mouse,
        );
        assert_eq!(
            game.is_press_on_selected_unit, is_on_square,
            "cigars {cigars:?}"
        );
    }
}

type MakeParts = fn(&mut DialogWindowParts);

/// The parts of a dialog window object the port keeps.
struct DialogWindowParts {
    screen: Screen,
    table: EventTable,
    events: EventWindow,
    dialog: DialogWindow,
}

impl DialogWindowParts {
    /// The parts of an object every byte of which is `byte`.
    fn all_bytes(byte: u8) -> DialogWindowParts {
        let word = i16::from_le_bytes([byte; 2]);
        let long = u32::from_le_bytes([byte; 4]);
        DialogWindowParts {
            screen: Screen {
                style: word,
                color_table: FarPointer(long),
                window: WindowRef(long),
                unread_word: word,
                disabled: byte as i8,
            },
            table: EventTable {
                handlers: [Handler(long); EVENT_COUNT],
            },
            events: EventWindow {
                menu: FarPointer(long),
                min_track_width: word,
                min_track_height: word,
                max_track_width: word,
                max_track_height: word,
                running: word,
                horizontal_page: word,
                vertical_page: word,
                menu_handler: Handler(long),
                command_handler: Handler(long),
                left_button_word: word,
                right_button_word: word,
            },
            dialog: DialogWindow {
                first_control: FarPointer(long),
                ok_button: FarPointer(long),
                cancel_button: FarPointer(long),
                keyboard_nav: byte as i8,
            },
        }
    }

    /// The fields in the order and at the widths of the original's class.
    fn bytes(&self) -> Vec<u8> {
        let Self {
            screen,
            table,
            events,
            dialog,
        } = self;
        let mut bytes = event_window_bytes(screen, table, events);
        bytes.extend(dialog.first_control.0.to_le_bytes());
        bytes.extend(dialog.ok_button.0.to_le_bytes());
        bytes.extend(dialog.cancel_button.0.to_le_bytes());
        bytes.push(dialog.keyboard_nav as u8);
        bytes
    }
}

/// The fields of an event window object in the order and at the widths of the original's
/// class.
fn event_window_bytes(screen: &Screen, table: &EventTable, events: &EventWindow) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(screen.style.to_le_bytes());
    bytes.extend(screen.color_table.0.to_le_bytes());
    bytes.extend(screen.window.0.to_le_bytes());
    bytes.extend(screen.unread_word.to_le_bytes());
    bytes.push(screen.disabled as u8);
    for handler in table.handlers {
        bytes.extend(handler.0.to_le_bytes());
    }
    bytes.extend(events.menu.0.to_le_bytes());
    for word in [
        events.min_track_width,
        events.min_track_height,
        events.max_track_width,
        events.max_track_height,
        events.running,
        events.horizontal_page,
        events.vertical_page,
    ] {
        bytes.extend(word.to_le_bytes());
    }
    bytes.extend(events.menu_handler.0.to_le_bytes());
    bytes.extend(events.command_handler.0.to_le_bytes());
    bytes.extend(events.left_button_word.to_le_bytes());
    bytes.extend(events.right_button_word.to_le_bytes());
    bytes
}

/// Every byte of the object the same before: nought, all ones and between. The bytes the
/// port does not keep are left as they were by the original too.
#[test]
fn each_part_of_a_dialog_window_object_is_made_as_in_the_original() {
    const BYTES_BEFORE: [u8; 5] = [0, 1, 0x5a, 0x80, 0xff];
    const UNKEPT_BYTES_CHANGED: i16 = 0;
    let makers: [(&str, MakeParts); 27] = [
        ("Screen_ctor", |parts| screen_ctor(&mut parts.screen)),
        ("EventWin_ctor_1008_d500", |parts| {
            event_win_ctor_1008_d500(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("DialogWin_ctor_1008_e502", |parts| {
            dialog_win_ctor_1008_e502(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
        ("EventWin_ctor_1010_28a9", |parts| {
            event_win_ctor_1010_28a9(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("EventWin_ctor_1010_efd1", |parts| {
            event_win_ctor_1010_efd1(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("EventWin_ctor_1020_af50", |parts| {
            event_win_ctor_1020_af50(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("EventWin_ctor_1030_f182", |parts| {
            event_win_ctor_1030_f182(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("EventWin_ctor_1038_8a1d", |parts| {
            event_win_ctor_1038_8a1d(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("EventWin_ctor_1040_b2a4", |parts| {
            event_win_ctor_1040_b2a4(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("EventWin_ctor_1048_ebff", |parts| {
            event_win_ctor_1048_ebff(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("EventWin_ctor_1050_956d", |parts| {
            event_win_ctor_1050_956d(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("EventWin_ctor_1058_c709", |parts| {
            event_win_ctor_1058_c709(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("EventWin_ctor_1060_6a56", |parts| {
            event_win_ctor_1060_6a56(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("EventWin_ctor_1060_850b", |parts| {
            event_win_ctor_1060_850b(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("EventWin_ctor_1068_e549", |parts| {
            event_win_ctor_1068_e549(&mut parts.screen, &mut parts.table, &mut parts.events)
        }),
        ("DialogWin_ctor_1010_2ee7", |parts| {
            dialog_win_ctor_1010_2ee7(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
        ("DialogWin_ctor_1010_ec79", |parts| {
            dialog_win_ctor_1010_ec79(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
        ("DialogWin_ctor_1020_ad8c", |parts| {
            dialog_win_ctor_1020_ad8c(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
        ("DialogWin_ctor_1030_efa0", |parts| {
            dialog_win_ctor_1030_efa0(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
        ("DialogWin_ctor_1038_8b66", |parts| {
            dialog_win_ctor_1038_8b66(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
        ("DialogWin_ctor_1040_af9c", |parts| {
            dialog_win_ctor_1040_af9c(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
        ("DialogWin_ctor_1048_e757", |parts| {
            dialog_win_ctor_1048_e757(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
        ("DialogWin_ctor_1050_9316", |parts| {
            dialog_win_ctor_1050_9316(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
        ("DialogWin_ctor_1058_c57c", |parts| {
            dialog_win_ctor_1058_c57c(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
        ("DialogWin_ctor_1060_6c34", |parts| {
            dialog_win_ctor_1060_6c34(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
        ("DialogWin_ctor_1060_89b6", |parts| {
            dialog_win_ctor_1060_89b6(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
        ("DialogWin_ctor_1068_e299", |parts| {
            dialog_win_ctor_1068_e299(
                &mut parts.screen,
                &mut parts.table,
                &mut parts.events,
                &mut parts.dialog,
            )
        }),
    ];
    for (routine, make) in makers {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for byte in BYTES_BEFORE {
            oracle_input.push(byte);
            let mut parts = DialogWindowParts::all_bytes(byte);
            make(&mut parts);
            ported_results.extend(parts.bytes());
            ported_results.extend(UNKEPT_BYTES_CHANGED.to_le_bytes());
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// A game window object every byte of which is `byte`.
fn game_window_of_all_bytes(byte: u8) -> GameWindowParts {
    let parts = DialogWindowParts::all_bytes(byte);
    GameWindowParts {
        port: filled_port(byte),
        screen: parts.screen,
        table: parts.table,
        events: parts.events,
        dialog: parts.dialog,
        game: GameWindow {
            relayout: Handler(u32::from_le_bytes([byte; 4])),
        },
    }
}

/// A game window object's fields in the order and at the widths of the original's class,
/// with none of the bytes the port does not keep changed.
fn game_window_bytes(window: &GameWindowParts) -> Vec<u8> {
    const UNKEPT_BYTES_CHANGED: i16 = 0;
    let dialog_parts = DialogWindowParts {
        screen: window.screen,
        table: window.table,
        events: window.events,
        dialog: window.dialog,
    };
    let mut bytes = port_bytes(&window.port);
    bytes.extend(dialog_parts.bytes());
    bytes.extend(UNKEPT_BYTES_CHANGED.to_le_bytes());
    bytes.extend(window.game.relayout.0.to_le_bytes());
    bytes
}

const BYTES_BEFORE_MAKING: [u8; 5] = [0, 1, 0x5a, 0x80, 0xff];
type MakeGameWindow = fn(&mut GameWindowParts);
type MakeSuperWindow = fn(&mut SuperWindowParts);
type MakeChildWindow = fn(&mut ChildWindowParts, &mut Control);

/// Every byte of the object the same before, as for the parts of a dialog window.
#[test]
fn each_maker_of_a_game_window_object_matches_the_original() {
    let makers: [(&str, MakeGameWindow); 14] = [
        ("GameWin_ctor_1008_d8ee", game_win_ctor_1008_d8ee),
        ("GameWin_ctor_1010_2bd6", game_win_ctor_1010_2bd6),
        ("GameWin_ctor_1010_e2f8", game_win_ctor_1010_e2f8),
        ("GameWin_ctor_1020_aa4a", game_win_ctor_1020_aa4a),
        ("GameWin_ctor_1030_ed63", game_win_ctor_1030_ed63),
        ("GameWin_ctor_1038_89a6", game_win_ctor_1038_89a6),
        ("GameWin_ctor_1040_a6a2", game_win_ctor_1040_a6a2),
        ("GameWin_ctor_1048_dc74", game_win_ctor_1048_dc74),
        ("GameWin_ctor_1050_84a8", game_win_ctor_1050_84a8),
        ("GameWin_ctor_1058_bf4a", game_win_ctor_1058_bf4a),
        ("GameWin_ctor_1060_69df", game_win_ctor_1060_69df),
        ("GameWin_ctor_1060_8494", game_win_ctor_1060_8494),
        ("GameWin_ctor_1068_d654", game_win_ctor_1068_d654),
        ("DebugWin_ctor", debug_win_ctor),
    ];
    for (routine, make) in makers {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for byte in BYTES_BEFORE_MAKING {
            oracle_input.push(byte);
            let mut window = game_window_of_all_bytes(byte);
            make(&mut window);
            ported_results.extend(game_window_bytes(&window));
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// A child window object every byte of which is `byte`, and its button that makes it small.
fn child_window_of_all_bytes(byte: u8) -> (ChildWindowParts, Control) {
    let window = ChildWindowParts {
        window: game_window_of_all_bytes(byte),
        frame: ChildWindow::default(),
        message: OwnMessage {
            is_active: true,
            kind: byte,
            ..OwnMessage::BLANK
        },
        minimize_button: filled_image_button(byte),
    };
    (window, filled_control(byte))
}

/// A child window object's parts as the oracle writes them, where every byte of the
/// object was `byte` before it was made.
fn child_window_bytes(window: &ChildWindowParts, minimize_control: &Control, byte: u8) -> Vec<u8> {
    let mut bytes = game_window_bytes(&window.window);
    bytes.push(u8::from(window.message.is_active));
    bytes.push(window.message.kind);
    bytes.extend(image_button_bytes(
        minimize_control,
        &window.minimize_button,
        byte,
    ));
    bytes
}

const OTHER_CHILD_WINDOW_BYTES_CHANGED: i16 = 0;

/// Every byte of the object the same before, as for a game window object.
#[test]
fn each_copy_of_col_child_ctor_matches_the_original() {
    let makers: [(&str, MakeChildWindow); 3] = [
        ("ColChild_ctor_1008_e67b", col_child_ctor_1008_e67b),
        ("ColChild_ctor_1048_e93b", col_child_ctor_1048_e93b),
        ("MapWin_ctor", map_win_ctor),
    ];
    for (routine, make) in makers {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for byte in BYTES_BEFORE_MAKING {
            oracle_input.push(byte);
            let (mut window, mut minimize_control) = child_window_of_all_bytes(byte);
            make(&mut window, &mut minimize_control);
            ported_results.extend(child_window_bytes(&window, &minimize_control, byte));
            ported_results.extend(OTHER_CHILD_WINDOW_BYTES_CHANGED.to_le_bytes());
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

type MakeChoiceWindow = fn(&mut ChoiceWindowParts, &mut Control, &mut Control);

/// Every byte of the object the same before, as for a game window object.
#[test]
fn each_maker_of_a_choice_window_matches_the_original() {
    const OTHER_BYTES_CHANGED: i16 = 0;
    let makers: [(&str, MakeChoiceWindow); 3] = [
        ("SetDifficulty_ctor", set_difficulty_ctor),
        ("SetNations_ctor", set_nations_ctor),
        ("Customize_ctor", customize_ctor),
    ];
    for (routine, make) in makers {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for byte in BYTES_BEFORE_MAKING {
            oracle_input.push(byte);
            let mut accept_control = filled_control(byte);
            let mut cancel_control = filled_control(byte);
            let mut window = ChoiceWindowParts {
                window: game_window_of_all_bytes(byte),
                accept_button: filled_button(byte),
                cancel_button: filled_button(byte),
                picture: filled_port(byte),
            };
            make(&mut window, &mut accept_control, &mut cancel_control);
            ported_results.extend(game_window_bytes(&window.window));
            ported_results.extend(button_bytes(&accept_control, &window.accept_button));
            ported_results.extend(button_bytes(&cancel_control, &window.cancel_button));
            ported_results.extend(port_bytes(&window.picture));
            ported_results.extend(OTHER_BYTES_CHANGED.to_le_bytes());
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Every byte of the object the same before, as for a child window object.
#[test]
fn europe_win_ctor_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for byte in BYTES_BEFORE_MAKING {
        oracle_input.push(byte);
        let (child, minimize) = child_window_of_all_bytes(byte);
        let mut controls = EuropeWindowControls {
            minimize,
            region: filled_control(byte),
            recruit: filled_control(byte),
            train: filled_control(byte),
            purchase: filled_control(byte),
            image: filled_control(byte),
        };
        let mut window = EuropeWindowParts {
            child,
            recruit_button: filled_button(byte),
            train_button: filled_button(byte),
            purchase_button: filled_button(byte),
            image_button: filled_image_button(byte),
            picture: filled_port(byte),
        };
        europe_win_ctor(&mut window, &mut controls);
        ported_results.extend(child_window_bytes(&window.child, &controls.minimize, byte));
        ported_results.extend(control_bytes(&controls.region));
        ported_results.extend([byte; REGION_ROUTINE_BYTES]);
        ported_results.extend(button_bytes(&controls.recruit, &window.recruit_button));
        ported_results.extend(button_bytes(&controls.train, &window.train_button));
        ported_results.extend(button_bytes(&controls.purchase, &window.purchase_button));
        ported_results.extend(image_button_bytes(
            &controls.image,
            &window.image_button,
            byte,
        ));
        ported_results.extend(port_bytes(&window.picture));
        ported_results.extend(OTHER_CHILD_WINDOW_BYTES_CHANGED.to_le_bytes());
    }
    assert_matches_original("EuropeWin_ctor", &oracle_input, &ported_results);
}

/// Where a region's five routines are, which its making leaves alone.
const REGION_ROUTINE_BYTES: usize = 20;

/// Every byte of the object the same before, as for a child window object.
#[test]
fn colony_win_ctor_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for byte in BYTES_BEFORE_MAKING {
        oracle_input.push(byte);
        let (child, minimize) = child_window_of_all_bytes(byte);
        let mut controls = ColonyWindowControls {
            minimize,
            region: filled_control(byte),
            panel_buttons: [filled_control(byte); COLONY_PANEL_BUTTONS],
            buy: filled_control(byte),
            change: filled_control(byte),
            exit: filled_control(byte),
        };
        let mut window = ColonyWindowParts {
            child,
            background: filled_port(byte),
            terrain: filled_port(byte),
            panel_buttons: [filled_image_button(byte); COLONY_PANEL_BUTTONS],
            buy_button: filled_button(byte),
            change_button: filled_button(byte),
            exit_button: filled_image_button(byte),
        };
        colony_win_ctor(&mut window, &mut controls);
        ported_results.extend(child_window_bytes(&window.child, &controls.minimize, byte));
        ported_results.extend(control_bytes(&controls.region));
        ported_results.extend([byte; REGION_ROUTINE_BYTES]);
        ported_results.extend(port_bytes(&window.background));
        ported_results.extend(port_bytes(&window.terrain));
        for (control, button) in controls.panel_buttons.iter().zip(&window.panel_buttons) {
            ported_results.extend(image_button_bytes(control, button, byte));
        }
        ported_results.extend(button_bytes(&controls.buy, &window.buy_button));
        ported_results.extend(button_bytes(&controls.change, &window.change_button));
        ported_results.extend(image_button_bytes(
            &controls.exit,
            &window.exit_button,
            byte,
        ));
        ported_results.extend(OTHER_CHILD_WINDOW_BYTES_CHANGED.to_le_bytes());
    }
    assert_matches_original("ColonyWin_ctor", &oracle_input, &ported_results);
}

/// Every byte of the object the same before, as for a child window object.
#[test]
fn cdcontrol_win_ctor_matches_the_original() {
    // The two bytes after the push button, which the making leaves alone.
    const SPARE_BYTES: usize = 2;
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for byte in BYTES_BEFORE_MAKING {
        oracle_input.push(byte);
        let (child, minimize) = child_window_of_all_bytes(byte);
        let filled = filled_control(byte);
        let mut controls = MusicPanelControls {
            minimize,
            pause: filled,
            play: filled,
            track_up: filled,
            track_down: filled,
            stop: filled,
            spare: filled,
            close: filled,
        };
        let mut window = MusicPanelParts {
            child,
            pause_button: filled_image_button(byte),
            play_button: filled_image_button(byte),
            track_up_button: filled_image_button(byte),
            track_down_button: filled_image_button(byte),
            stop_button: filled_image_button(byte),
            spare_button: filled_button(byte),
            close_button: filled_image_button(byte),
        };
        cdcontrol_win_ctor(&mut window, &mut controls);
        ported_results.extend(child_window_bytes(&window.child, &controls.minimize, byte));
        for (control, button) in [
            (&controls.pause, &window.pause_button),
            (&controls.play, &window.play_button),
            (&controls.track_up, &window.track_up_button),
            (&controls.track_down, &window.track_down_button),
            (&controls.stop, &window.stop_button),
        ] {
            ported_results.extend(image_button_bytes(control, button, byte));
        }
        ported_results.extend(button_bytes(&controls.spare, &window.spare_button));
        ported_results.extend([byte; SPARE_BYTES]);
        ported_results.extend(image_button_bytes(
            &controls.close,
            &window.close_button,
            byte,
        ));
        ported_results.extend(OTHER_CHILD_WINDOW_BYTES_CHANGED.to_le_bytes());
    }
    assert_matches_original("CDControlWin_ctor", &oracle_input, &ported_results);
}

/// Every byte of the object the same before, as for a child window object.
/// Matches `oracle/groups/window_system.c`: each window of the main screen's own window.
const MAIN_REPORT_WINDOW: u32 = 0x0b0c_0001;
const MAIN_PEDIA_WINDOW: u32 = 0x0b0c_0002;
const MAIN_MAP_WINDOW: u32 = 0x0b0c_0003;
const MAIN_SMALL_MAP_WINDOW: u32 = 0x0b0c_0004;
const MAIN_PANEL_WINDOW: u32 = 0x0b0c_0005;

/// A game window of all nought bytes whose window object has a window of its own.
fn main_screen_window(window: u32) -> GameWindowParts {
    let mut parts = game_window_of_all_bytes(0);
    parts.screen.window = WindowRef(window);
    parts
}

/// The main window is the objects' window, and the main screen's windows are as the oracle
/// sets them: see `set_main_screen_windows` there. Its sizes are the system's answers, kept
/// small enough that what is worked out from them stays inside 16 bits: as tall as the
/// game's screen, taller, and shorter.
#[test]
fn main_win_default_desktop_matches_the_original() {
    const MAIN_WINDOW_SIZES: [u32; 3] = [480, 600, 400];
    let thunk: Thunk = |system, objects, given| {
        let mut game = Game::blank();
        game.main_window.window = objects.screen.window;
        game.modal_window = WindowRef(MODAL_WINDOW_MARK);
        let mut report = ReportWindowParts {
            child: child_window_of_all_bytes(0).0,
            close_button: filled_image_button(0),
            report: ReportWindow {
                kind: REPORT_SHOWN,
                is_modal: given.long_number as u8,
                ..ReportWindow::default()
            },
        };
        report.child.window.screen.window = WindowRef(MAIN_REPORT_WINDOW);
        report.child.window.events.running = 1;
        let mut pedia = PediaWindow {
            modal: objects.screen.disabled,
            ..PediaWindow::default()
        };
        let pedia_screen = Screen {
            window: WindowRef(MAIN_PEDIA_WINDOW),
            ..Screen::default()
        };
        let mut pedia_events = EventWindow::NOT_RUNNING;
        let (mut pedia_port, mut pedia_list_port) = (Port::default(), Port::default());
        let map = main_screen_window(MAIN_MAP_WINDOW);
        let small_map = main_screen_window(MAIN_SMALL_MAP_WINDOW);
        let mut panel = main_screen_window(MAIN_PANEL_WINDOW);
        panel.port.width = given.numbers[1];
        panel.port.height = given.numbers[2];
        let windows = MainScreenWindows {
            map: &map,
            small_map: &small_map,
            panel: &panel,
            report: &mut report,
            pedia: PediaWindowParts {
                window: &mut pedia,
                screen: &pedia_screen,
                event_window: &mut pedia_events,
                window_port: &mut pedia_port,
                list_port: &mut pedia_list_port,
            },
        };
        main_win_default_desktop(&mut game, system, &mut Controls::default(), windows);
        Outcome {
            result: game.modal_window.0 as i32,
            pair: (report.report.kind, pedia.category),
        }
    };
    assert_thunk_matches_answering("MainWin_DefaultDesktop", thunk, &MAIN_WINDOW_SIZES);
}

/// The main screen as `run_MainWin_ResetWindows_cases` sets it: the map and the small map
/// laid out again when drawn, the panel not; the report and the encyclopedia as for
/// `MainWin_DefaultDesktop`. The cursor and the game's flags are the numbers given, with
/// the cheat menu's mark and without.
#[test]
fn main_win_reset_windows_matches_the_original() {
    const MAP_OBJECT: WindowRef = WindowRef(1);
    const PANEL_OBJECT: WindowRef = WindowRef(2);
    const SMALL_MAP_OBJECT: WindowRef = WindowRef(3);
    const GAME_FLAGS_OFFSET: usize = 2;
    let thunk: Thunk = |system, objects, given| {
        let mut game = Game::blank();
        game.main_window.window = objects.screen.window;
        game.modal_window = WindowRef(MODAL_WINDOW_MARK);
        game.cursor.column = given.numbers[0];
        game.cursor.row = given.numbers[1];
        game.header.0[GAME_FLAGS_OFFSET..GAME_FLAGS_OFFSET + 2]
            .copy_from_slice(&given.numbers[2].to_le_bytes());
        let mut report = ReportWindowParts {
            child: child_window_of_all_bytes(0).0,
            close_button: filled_image_button(0),
            report: ReportWindow {
                kind: REPORT_SHOWN,
                is_modal: given.long_number as u8,
                ..ReportWindow::default()
            },
        };
        report.child.window.screen.window = WindowRef(MAIN_REPORT_WINDOW);
        report.child.window.events.running = 1;
        let mut pedia = PediaWindow {
            modal: objects.screen.disabled,
            ..PediaWindow::default()
        };
        let pedia_screen = Screen {
            window: WindowRef(MAIN_PEDIA_WINDOW),
            ..Screen::default()
        };
        let mut pedia_events = EventWindow::NOT_RUNNING;
        let (mut pedia_port, mut pedia_list_port) = (Port::default(), Port::default());
        let mut map = main_screen_window(MAIN_MAP_WINDOW);
        map.game.relayout = RELAYOUT_HANDLER;
        let panel = main_screen_window(MAIN_PANEL_WINDOW);
        let mut small_map = main_screen_window(MAIN_SMALL_MAP_WINDOW);
        small_map.game.relayout = RELAYOUT_HANDLER;
        let windows = WindowsDrawnAfresh {
            map: MainScreenWindow {
                object: MAP_OBJECT,
                parts: &map,
            },
            small_map: MainScreenWindow {
                object: SMALL_MAP_OBJECT,
                parts: &small_map,
            },
            panel: MainScreenWindow {
                object: PANEL_OBJECT,
                parts: &panel,
            },
            report: &mut report,
            pedia: PediaWindowParts {
                window: &mut pedia,
                screen: &pedia_screen,
                event_window: &mut pedia_events,
                window_port: &mut pedia_port,
                list_port: &mut pedia_list_port,
            },
        };
        let main_event_window = EventWindow {
            menu: FarPointer(0x1108_0002),
            ..EventWindow::NOT_RUNNING
        };
        main_win_reset_windows(
            &mut game,
            system,
            &mut Controls::default(),
            windows,
            &objects.menu,
            &main_event_window,
        );
        let flags = i16::from_le_bytes([
            game.header.0[GAME_FLAGS_OFFSET],
            game.header.0[GAME_FLAGS_OFFSET + 1],
        ]);
        Outcome {
            result: (game.event_window.0 as i32) << 16 | i32::from(flags as u16),
            pair: (game.view.center_column, game.view.center_row),
        }
    };
    assert_thunk_matches_answering("MainWin_ResetWindows", thunk, &[0]);
}

/// BUG(1995) B83: with no window's event handled, the original would close a report at the
/// null pointer; the port stops.
#[test]
#[should_panic(expected = "ReportWin_OnTradeRouteExtraClick closes the report at the null pointer")]
fn the_trade_route_extra_click_with_no_window_stops() {
    let mut game = Game::blank();
    let mut system = quiet_system();
    let mut window = ReportWindowParts {
        child: child_window_of_all_bytes(0).0,
        close_button: image_button_to_end(),
        report: ReportWindow::default(),
    };
    report_win_on_trade_route_extra_click(
        &mut game,
        &mut system,
        &mut Controls::default(),
        &mut window,
    );
}

#[test]
fn report_win_ctor_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for byte in BYTES_BEFORE_MAKING {
        oracle_input.push(byte);
        let (child, mut minimize_control) = child_window_of_all_bytes(byte);
        let mut close_control = filled_control(byte);
        let mut window = ReportWindowParts {
            child,
            close_button: filled_image_button(byte),
            report: ReportWindow::default(),
        };
        report_win_ctor(&mut window, &mut minimize_control, &mut close_control);
        ported_results.extend(child_window_bytes(&window.child, &minimize_control, byte));
        ported_results.extend(image_button_bytes(
            &close_control,
            &window.close_button,
            byte,
        ));
        ported_results.extend(OTHER_CHILD_WINDOW_BYTES_CHANGED.to_le_bytes());
    }
    assert_matches_original("ReportWin_ctor", &oracle_input, &ported_results);
}

type RunOnLogWindow = fn(&mut LogWindow);

/// Every byte of the object the same before.
#[test]
fn the_log_window_is_made_and_let_go_of_as_in_the_original() {
    const NAME: FarPointer = FarPointer(0x1068_2ac0);
    let routines: [(&str, RunOnLogWindow); 2] = [
        ("LogWindow_ctor", |log| log_window_ctor(log, NAME)),
        ("LogWindow_dtor", log_window_dtor),
    ];
    for (routine, run) in routines {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for byte in BYTES_BEFORE_MAKING {
            oracle_input.push(byte);
            let mut log = LogWindow {
                unused: i16::from_le_bytes([byte; 2]),
            };
            run(&mut log);
            ported_results.extend(log.unused.to_le_bytes());
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// A list's three pointers as the original holds them, for a list the port holds empty.
fn empty_list_bytes<T>(list: &VList<T>) -> [u8; 12] {
    assert!(
        list.first.is_none() && list.last.is_none() && list.cur.is_none(),
        "the list is not empty"
    );
    [0; 12]
}

/// Every byte of the object the same before, as for a child window object. The list the
/// port holds starts empty, as no other list is held by the port.
#[test]
fn pedia_win_ctor_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for byte in BYTES_BEFORE_MAKING {
        oracle_input.push(byte);
        let word = i16::from_le_bytes([byte; 2]);
        let (child, minimize) = child_window_of_all_bytes(byte);
        let mut controls = PediaWindowControls {
            minimize,
            close: filled_control(byte),
            scroll_bar: filled_control(byte),
        };
        let mut entries = PediaEntries::new();
        entries.chosen = word;
        entries.count = word;
        entries.page = word;
        entries.wanted = word;
        let mut window = PediaWindowObject {
            child,
            close_button: filled_image_button(byte),
            scroll_bar: filled_scroll_bar(byte),
            list_port: filled_port(byte),
            entries,
            window: PediaWindow {
                kind: word,
                category: word,
                scroll_bar_made: byte as i8,
                modal: byte as i8,
                initialised: byte as i8,
            },
        };
        pedia_win_ctor(&mut window, &mut controls);
        ported_results.extend(child_window_bytes(&window.child, &controls.minimize, byte));
        ported_results.extend(image_button_bytes(
            &controls.close,
            &window.close_button,
            byte,
        ));
        ported_results.extend(scroll_bar_bytes(&controls.scroll_bar, &window.scroll_bar));
        ported_results.extend(port_bytes(&window.list_port));
        ported_results.extend(empty_list_bytes(&window.entries.list));
        let page_count = word;
        for number in [
            window.window.kind,
            window.entries.chosen,
            window.entries.count,
            page_count,
            window.entries.page,
            window.entries.wanted,
        ] {
            ported_results.extend(number.to_le_bytes());
        }
        let scroll_bar_built = byte;
        let last_byte = byte;
        ported_results.extend([
            scroll_bar_built,
            window.window.modal as u8,
            window.window.initialised as u8,
            last_byte,
        ]);
        ported_results.extend(OTHER_CHILD_WINDOW_BYTES_CHANGED.to_le_bytes());
    }
    assert_matches_original("PediaWin_ctor", &oracle_input, &ported_results);
}

/// Every byte of the object the same before, as for a child window object.
#[test]
fn stat_win_ctor_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for byte in BYTES_BEFORE_MAKING {
        oracle_input.push(byte);
        let (child, mut minimize_control) = child_window_of_all_bytes(byte);
        let mut window = StatWindowParts {
            child,
            picture: filled_port(byte),
        };
        stat_win_ctor(&mut window, &mut minimize_control);
        ported_results.extend(child_window_bytes(&window.child, &minimize_control, byte));
        ported_results.extend(port_bytes(&window.picture));
        ported_results.extend(OTHER_CHILD_WINDOW_BYTES_CHANGED.to_le_bytes());
    }
    assert_matches_original("StatWin_ctor", &oracle_input, &ported_results);
}

/// Every byte of the object the same before, as for a child window object.
#[test]
fn mini_win_ctor_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for byte in BYTES_BEFORE_MAKING {
        oracle_input.push(byte);
        let (child, mut minimize_control) = child_window_of_all_bytes(byte);
        let mut window = MiniWindowObject {
            child,
            menu: Menu {
                handle: i16::from_le_bytes([byte; 2]),
            },
        };
        mini_win_ctor(&mut window, &mut minimize_control);
        ported_results.extend(child_window_bytes(&window.child, &minimize_control, byte));
        ported_results.extend(window.menu.handle.to_le_bytes());
        ported_results.extend(OTHER_CHILD_WINDOW_BYTES_CHANGED.to_le_bytes());
    }
    assert_matches_original("MiniWin_ctor", &oracle_input, &ported_results);
}

/// Every byte of the object the same before, as for a game window object.
#[test]
fn each_copy_of_super_win_ctor_matches_the_original() {
    const UNKEPT_BYTES_CHANGED: i16 = 0;
    let makers: [(&str, MakeSuperWindow); 3] = [
        ("SuperWin_ctor_1020_ac8d", super_win_ctor_1020_ac8d),
        ("SuperWin_ctor_1038_879e", super_win_ctor_1038_879e),
        ("SuperWin_ctor_1060_6068", super_win_ctor_1060_6068),
    ];
    for (routine, make) in makers {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for byte in BYTES_BEFORE_MAKING {
            oracle_input.push(byte);
            let backdrop = DialogWindowParts::all_bytes(byte);
            let mut window = SuperWindowParts {
                window: game_window_of_all_bytes(byte),
                backdrop_screen: backdrop.screen,
                backdrop_table: backdrop.table,
                backdrop_events: backdrop.events,
                saved_colors: [0; GAME_COLOR_BYTES],
            };
            make(&mut window);
            ported_results.extend(game_window_bytes(&window.window));
            ported_results.extend(event_window_bytes(
                &window.backdrop_screen,
                &window.backdrop_table,
                &window.backdrop_events,
            ));
            ported_results.extend(UNKEPT_BYTES_CHANGED.to_le_bytes());
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Where the window object a control may be in is, as far as the controls know.
const WINDOW_OBJECT_ADDRESS: u32 = 0x1060_3000;

type ControlEnding = fn(&mut NotingSystem, &mut Controls, &mut DialogWindow, FarPointer);

/// A control let go of: the chain of the window object it may be in, each control's id,
/// which control it is, whether it is in the window, and its kind and handle.
struct ControlEndingCase {
    chain: Vec<usize>,
    ids: [i16; CHAINED_CONTROLS],
    ended: usize,
    is_in_window: bool,
    kind: i16,
    handle: i16,
}

impl ControlEndingCase {
    fn case_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![chain_byte(self.chain.first().copied())];
        bytes.extend((0..CHAINED_CONTROLS).map(|which| chain_byte(self.next_of(which))));
        for id in self.ids {
            bytes.extend(id.to_le_bytes());
        }
        bytes.push(self.ended as u8);
        bytes.push(u8::from(self.is_in_window));
        bytes.extend(self.kind.to_le_bytes());
        bytes.extend(self.handle.to_le_bytes());
        bytes
    }

    fn next_of(&self, which: usize) -> Option<usize> {
        let place = self.chain.iter().position(|&chained| chained == which)?;
        self.chain.get(place + 1).copied()
    }

    fn window_and_controls(&self) -> (DialogWindow, Controls) {
        let window = DialogWindow {
            first_control: address_of_chained_control(self.chain.first().copied()),
            ..DialogWindow::default()
        };
        let mut controls = Controls::default();
        for which in 0..CHAINED_CONTROLS {
            let mut control = Control {
                id: self.ids[which],
                next: address_of_chained_control(self.next_of(which)),
                ..Control::default()
            };
            if which == self.ended {
                control.window = if self.is_in_window {
                    WindowRef(WINDOW_OBJECT_ADDRESS)
                } else {
                    WindowRef::NONE
                };
                control.kind = self.kind;
                control.system_window = self.handle;
            }
            controls.keep_at(address_of_chained_control(Some(which)), control);
        }
        (window, controls)
    }
}

fn chain_bytes_of(window: &DialogWindow, controls: &Controls) -> Vec<u8> {
    let number_of = |address: FarPointer| {
        (address != FarPointer::NONE).then(|| chained_control_at(address) as usize)
    };
    let mut bytes = vec![chain_byte(number_of(window.first_control))];
    for which in 0..CHAINED_CONTROLS {
        let control = controls
            .get(address_of_chained_control(Some(which)))
            .expect("every chained control is kept");
        bytes.push(chain_byte(number_of(control.next)));
    }
    bytes
}

/// Each control of each chain let go of, in the window or not, with ids that differ and
/// ids that repeat; kinds that the system closes and the radio set, which it does not;
/// handles of no window, and of windows at the ends of what 16 bits hold. Every chain for
/// the control every kind starts with, a few for each kind.
fn control_endings(chains: &[Vec<usize>]) -> Vec<ControlEndingCase> {
    const IDS: [[i16; CHAINED_CONTROLS]; 2] = [[1, 2, 3], [5, 5, 5]];
    const KINDS_AND_HANDLES: [(i16, i16); 4] = [(6, 0x2a5), (3, 0), (0, -1), (2, i16::MAX)];
    let mut cases = Vec::new();
    for chain in chains {
        for ids in IDS {
            for ended in 0..CHAINED_CONTROLS {
                for is_in_window in [false, true] {
                    for (kind, handle) in KINDS_AND_HANDLES {
                        cases.push(ControlEndingCase {
                            chain: chain.clone(),
                            ids,
                            ended,
                            is_in_window,
                            kind,
                            handle,
                        });
                    }
                }
            }
        }
    }
    cases
}

/// Matches `oracle/groups/window_system.c`: the surfaces of an image button's pictures.
const RELEASED_PICTURE_SURFACE: u32 = 0x0b0b_0001;
const PRESSED_PICTURE_SURFACE: u32 = 0x0b0b_0002;
/// Matches `oracle/groups/window_system.c`: the surface of the information panel's picture.
const STAT_PICTURE_SURFACE: u32 = 0x0b0b_0003;

/// An image button whose pictures show which is let go of when.
fn image_button_to_end() -> ImageButton {
    ImageButton {
        released_face: picture_on(RELEASED_PICTURE_SURFACE),
        pressed_face: picture_on(PRESSED_PICTURE_SURFACE),
        ..ImageButton::default()
    }
}

#[test]
fn each_control_destructor_matches_the_original() {
    let every_chain = every_chain();
    let some_chains: Vec<Vec<usize>> = every_chain
        .iter()
        .filter(|chain| chain.len() != 1)
        .step_by(3)
        .cloned()
        .collect();
    let endings: [(&str, ControlEnding, &[Vec<usize>]); 23] = [
        (
            "DlgControl_dtor_1008_ec94",
            |s, c, w, a| dlg_control_dtor_1008_ec94(s, c, w, a),
            &every_chain,
        ),
        (
            "SButton_dtor_1008_e9d0",
            |s, c, w, a| sbutton_dtor_1008_e9d0(s, c, w, a),
            &some_chains,
        ),
        (
            "SCheckBox_dtor",
            |s, c, w, a| scheck_box_dtor(s, c, w, a),
            &some_chains,
        ),
        (
            "SRegion_dtor_1008_ea2c",
            |s, c, w, a| sregion_dtor_1008_ea2c(s, c, w, a),
            &some_chains,
        ),
        (
            "SScrollBar_dtor",
            |s, c, w, a| sscroll_bar_dtor(s, c, w, a),
            &some_chains,
        ),
        (
            "SEditBox_dtor_1050_8171",
            |s, c, w, a| sedit_box_dtor_1050_8171(s, c, w, a),
            &some_chains,
        ),
        (
            "SListBox_dtor",
            |s, c, w, a| slist_box_dtor(s, c, w, a),
            &some_chains,
        ),
        (
            "SImageButton_dtor_1008_e8ee",
            |s, c, w, a| simage_button_dtor_1008_e8ee(s, c, w, a, &mut image_button_to_end()),
            &some_chains,
        ),
        (
            "DlgControl_dtor_1030_f0a2",
            |s, c, w, a| dlg_control_dtor_1030_f0a2(s, c, w, a),
            &some_chains,
        ),
        (
            "DlgControl_dtor_1040_b177",
            |s, c, w, a| dlg_control_dtor_1040_b177(s, c, w, a),
            &some_chains,
        ),
        (
            "DlgControl_dtor_1048_edb3",
            |s, c, w, a| dlg_control_dtor_1048_edb3(s, c, w, a),
            &some_chains,
        ),
        (
            "DlgControl_dtor_1050_92a3",
            |s, c, w, a| dlg_control_dtor_1050_92a3(s, c, w, a),
            &some_chains,
        ),
        (
            "DlgControl_dtor_1058_c46c",
            |s, c, w, a| dlg_control_dtor_1058_c46c(s, c, w, a),
            &some_chains,
        ),
        (
            "DlgControl_dtor_1068_e376",
            |s, c, w, a| dlg_control_dtor_1068_e376(s, c, w, a),
            &some_chains,
        ),
        (
            "SButton_dtor_1030_ee2d",
            |s, c, w, a| sbutton_dtor_1030_ee2d(s, c, w, a),
            &some_chains,
        ),
        (
            "SButton_dtor_1040_ad2b",
            |s, c, w, a| sbutton_dtor_1040_ad2b(s, c, w, a),
            &some_chains,
        ),
        (
            "SButton_dtor_1048_eaee",
            |s, c, w, a| sbutton_dtor_1048_eaee(s, c, w, a),
            &some_chains,
        ),
        (
            "SButton_dtor_1050_81cd",
            |s, c, w, a| sbutton_dtor_1050_81cd(s, c, w, a),
            &some_chains,
        ),
        (
            "SButton_dtor_1058_bbb9",
            |s, c, w, a| sbutton_dtor_1058_bbb9(s, c, w, a),
            &some_chains,
        ),
        (
            "SButton_dtor_1068_d9c9",
            |s, c, w, a| sbutton_dtor_1068_d9c9(s, c, w, a),
            &some_chains,
        ),
        (
            "SEditBox_dtor_1068_e0de",
            |s, c, w, a| sedit_box_dtor_1068_e0de(s, c, w, a),
            &some_chains,
        ),
        (
            "SImageButton_dtor_1048_ea6a",
            |s, c, w, a| simage_button_dtor_1048_ea6a(s, c, w, a, &mut image_button_to_end()),
            &some_chains,
        ),
        (
            "SRegion_dtor_1050_8285",
            |s, c, w, a| sregion_dtor_1050_8285(s, c, w, a),
            &some_chains,
        ),
    ];
    for (routine, end, chains) in endings {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for case in control_endings(chains) {
            oracle_input.extend(case.case_bytes());
            let (mut window, mut controls) = case.window_and_controls();
            let mut system = noting_system(0);
            let ended = address_of_chained_control(Some(case.ended));
            end(&mut system, &mut controls, &mut window, ended);
            extend_with_calls(&mut ported_results, &system);
            ported_results.extend(chain_bytes_of(&window, &controls));
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Matches `oracle/groups/window_system.c`.
const RADIO_SHOWN_BUTTONS: i16 = 6;
const RADIO_MARK_STEP: i16 = 0x10;
/// Where the port's sets of buttons are kept, as far as the test's system knows: a set's
/// mark is how far past this its memory is.
const RADIO_BUTTONS_ADDRESS: u32 = 0x0a0b_0000;

/// Sets of fewer buttons than none, none, one and all the oracle's, in memory of several
/// marks.
#[test]
fn sradio_set_show_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for count in [-1, 0, 1, 2, RADIO_SHOWN_BUTTONS] {
        for mark in [0u8, 1, 7, 0xff] {
            oracle_input.extend(count.to_le_bytes());
            oracle_input.push(mark);
            let radios = RadioSet {
                count,
                items: FarPointer(RADIO_BUTTONS_ADDRESS + u32::from(mark)),
                ..RadioSet::default()
            };
            let mut system = noting_system(0);
            sradio_set_show(&mut system, &radios);
            extend_with_calls(&mut ported_results, &system);
        }
    }
    assert_matches_original("SRadioSet_Show", &oracle_input, &ported_results);
}

/// Matches the keys `oracle/groups/window_system.c` gives the buttons of its sets.
const RADIO_HOTKEYS: [Hotkey; 4] = [
    Hotkey {
        key: b'a' as i8,
        position: 0,
    },
    Hotkey {
        key: b'a' as i8,
        position: -1,
    },
    Hotkey {
        key: b'b' as i8,
        position: 3,
    },
    Hotkey {
        key: 0xe1_u8 as i8,
        position: 1,
    },
];
const MNEMONIC_RADIO_BUTTONS: i16 = 4;
const PUSH_BUTTON_KIND: i16 = 6;
const NO_KEY: i16 = -1;

/// One control of a dialog window that `dialog_mnemonic` is checked on, as the oracle's
/// `mnemonic_control` gives it.
#[derive(Clone, Copy)]
struct MnemonicControl {
    kind: i16,
    hotkey: i8,
    hotkey_position: i16,
    enabled: i16,
    radio_count: i16,
    radio_mark: u8,
}

impl MnemonicControl {
    const REGION: MnemonicControl = MnemonicControl {
        kind: REGION_KIND,
        hotkey: b'a' as i8,
        hotkey_position: 0,
        enabled: 1,
        radio_count: 0,
        radio_mark: 0,
    };

    fn case_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(self.kind.to_le_bytes());
        bytes.extend(self.hotkey.to_le_bytes());
        bytes.extend(self.hotkey_position.to_le_bytes());
        bytes.extend(self.enabled.to_le_bytes());
        bytes.extend(self.radio_count.to_le_bytes());
        bytes.push(self.radio_mark);
        bytes
    }
}

/// The parts after their common one of the chained controls, each of which may be read only
/// as the kind of control it is.
struct MnemonicParts {
    kinds: [i16; CHAINED_CONTROLS],
    buttons: [Button; CHAINED_CONTROLS],
    check_boxes: [CheckBox; CHAINED_CONTROLS],
    radio_sets: [RadioSet; CHAINED_CONTROLS],
}

impl MnemonicParts {
    fn which_of_kind(&self, address: FarPointer, kind: i16) -> usize {
        let which = chained_control_at(address) as usize;
        assert_eq!(
            self.kinds[which], kind,
            "control {which} is read as a kind it is not"
        );
        which
    }
}

impl ControlParts for MnemonicParts {
    fn button(&self, address: FarPointer) -> &Button {
        &self.buttons[self.which_of_kind(address, PUSH_BUTTON_KIND)]
    }

    fn check_box(&self, address: FarPointer) -> &CheckBox {
        &self.check_boxes[self.which_of_kind(address, CHECK_BOX_KIND)]
    }

    fn radio_set(&self, address: FarPointer) -> &RadioSet {
        &self.radio_sets[self.which_of_kind(address, RADIO_SET_KIND)]
    }
}

/// Gathers the oracle's case and the port's answer for `key` pressed in a window whose
/// controls follow one another in the order of `chain`.
fn press_mnemonic(
    key: u8,
    chain: &[usize],
    given: &[MnemonicControl; CHAINED_CONTROLS],
    oracle_input: &mut Vec<u8>,
    ported_results: &mut Vec<u8>,
) {
    let next_of = |which: usize| {
        let place = chain.iter().position(|&chained| chained == which)?;
        chain.get(place + 1).copied()
    };
    oracle_input.push(key);
    oracle_input.push(chain_byte(chain.first().copied()));
    oracle_input.extend((0..CHAINED_CONTROLS).map(|which| chain_byte(next_of(which))));
    for control in given {
        oracle_input.extend(control.case_bytes());
    }

    let mut controls = Controls::default();
    for (which, control) in given.iter().enumerate() {
        controls.keep_at(
            address_of_chained_control(Some(which)),
            Control {
                kind: control.kind,
                hotkey: control.hotkey,
                hotkey_position: control.hotkey_position,
                next: address_of_chained_control(next_of(which)),
                system_window: FIRST_CHAINED_HANDLE + which as i16,
                ..Control::default()
            },
        );
    }
    let parts = MnemonicParts {
        kinds: given.map(|control| control.kind),
        buttons: given.map(|control| Button {
            enabled: control.enabled,
            ..Button::default()
        }),
        check_boxes: given.map(|control| CheckBox {
            enabled: control.enabled,
            ..CheckBox::default()
        }),
        radio_sets: given.map(|control| RadioSet {
            count: control.radio_count,
            items: FarPointer(RADIO_BUTTONS_ADDRESS + u32::from(control.radio_mark)),
            ..RadioSet::default()
        }),
    };
    let window = DialogWindow {
        first_control: address_of_chained_control(chain.first().copied()),
        ..DialogWindow::default()
    };
    let mut system = noting_system(0);
    let pressed = dialog_mnemonic(&mut system, &controls, &parts, &window, key as i8);
    ported_results.extend(pressed.to_le_bytes());
    extend_with_calls(ported_results, &system);
}

/// Keys in both cases, letters outside A to Z in both cases, no key, and a key nothing has.
const MNEMONIC_KEYS: [u8; 8] = [b'a', b'A', b'b', b'B', 0xc1, 0xe1, 0, b'z'];

/// One control of each kind, with each key, its letter marked or not, pressable or not, for
/// each key pressed.
#[test]
fn dialog_mnemonic_matches_the_original_for_one_control() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for kind in [
        REGION_KIND,
        CHECK_BOX_KIND,
        RADIO_SET_KIND,
        PUSH_BUTTON_KIND,
    ] {
        for hotkey in [b'a', b'A', b'b', 0xc1] {
            for hotkey_position in [0, 5, NO_KEY] {
                for enabled in [0, 1, -1] {
                    for key in MNEMONIC_KEYS {
                        let alone = MnemonicControl {
                            kind,
                            hotkey: hotkey as i8,
                            hotkey_position,
                            enabled,
                            radio_count: 2,
                            radio_mark: 0x0e,
                        };
                        let given = [alone, MnemonicControl::REGION, MnemonicControl::REGION];
                        press_mnemonic(key, &[0], &given, &mut oracle_input, &mut ported_results);
                    }
                }
            }
        }
    }
    assert_matches_original("dialog_mnemonic", &oracle_input, &ported_results);
}

/// Sets of fewer buttons than none, none, and one to all of the oracle's, with every key
/// each of their buttons can have, for each key a button can have and one none has.
#[test]
fn dialog_mnemonic_matches_the_original_for_radio_buttons() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for radio_count in -1..=MNEMONIC_RADIO_BUTTONS {
        let telling_bits = 2 * radio_count.max(0) as u32;
        for radio_mark in 0..(1u32 << telling_bits) {
            for key in [b'a', b'b', 0xe1, 0xc1] {
                let radios = MnemonicControl {
                    kind: RADIO_SET_KIND,
                    hotkey: b'a' as i8,
                    hotkey_position: NO_KEY,
                    enabled: 1,
                    radio_count,
                    radio_mark: radio_mark as u8,
                };
                let given = [radios, MnemonicControl::REGION, MnemonicControl::REGION];
                press_mnemonic(key, &[0], &given, &mut oracle_input, &mut ported_results);
            }
        }
    }
    assert_matches_original("dialog_mnemonic", &oracle_input, &ported_results);
}

/// Controls the key presses and controls it does not, in every order of all three, and
/// in every chain of some of them.
#[test]
fn dialog_mnemonic_matches_the_original_along_a_chain() {
    let button = |hotkey: u8, enabled: i16| MnemonicControl {
        kind: PUSH_BUTTON_KIND,
        hotkey: hotkey as i8,
        enabled,
        ..MnemonicControl::REGION
    };
    let setups = [
        button(b'a', 1),
        button(b'a', 0),
        MnemonicControl {
            kind: CHECK_BOX_KIND,
            ..MnemonicControl::REGION
        },
        MnemonicControl {
            kind: RADIO_SET_KIND,
            hotkey_position: NO_KEY,
            radio_count: 2,
            radio_mark: 0b10,
            ..MnemonicControl::REGION
        },
        MnemonicControl::REGION,
        button(b'b', 1),
    ];
    let chains = every_chain();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chain in chains
        .iter()
        .filter(|chain| chain.len() == CHAINED_CONTROLS)
    {
        for pattern in 0..setups.len().pow(CHAINED_CONTROLS as u32) {
            let given: [MnemonicControl; CHAINED_CONTROLS] = std::array::from_fn(|which| {
                setups[pattern / setups.len().pow(which as u32) % setups.len()]
            });
            press_mnemonic(b'a', chain, &given, &mut oracle_input, &mut ported_results);
        }
    }
    for (chain_number, chain) in chains.iter().enumerate() {
        for first_setup in 0..setups.len() {
            let given = std::array::from_fn(|which| setups[(first_setup + which) % setups.len()]);
            let key = cycled(b"ab", chain_number);
            press_mnemonic(key, chain, &given, &mut oracle_input, &mut ported_results);
        }
    }
    assert_matches_original("dialog_mnemonic", &oracle_input, &ported_results);
}

/// Each control ending of some chains, for sets of no buttons, of some and of as many as 16
/// bits hold, with no memory and with memory at handles at both ends of what 16 bits hold.
#[test]
fn radio_set_destructor_matches_the_original() {
    const ROUTINE: &str = "SRadioSet_dtor_1050_80a3";
    const COUNTS_AND_HANDLES: [(i16, i16); 5] =
        [(3, 0), (0, 7), (5, 1), (i16::MAX, -1), (-2, i16::MAX)];
    let some_chains: Vec<Vec<usize>> = every_chain().into_iter().step_by(4).collect();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in control_endings(&some_chains) {
        for (count, items_handle) in COUNTS_AND_HANDLES {
            oracle_input.extend(case.case_bytes());
            oracle_input.extend(count.to_le_bytes());
            oracle_input.extend(items_handle.to_le_bytes());
            let (mut window, mut controls) = case.window_and_controls();
            let mut system = noting_system(0);
            let ended = address_of_chained_control(Some(case.ended));
            let radios = RadioSet {
                count,
                items_handle,
                ..RadioSet::default()
            };
            sradio_set_dtor_1050_80a3(&mut system, &mut controls, &mut window, ended, &radios);
            extend_with_calls(&mut ported_results, &system);
            ported_results.extend(chain_bytes_of(&window, &controls));
        }
    }
    assert_matches_original(ROUTINE, &oracle_input, &ported_results);
}

/// Match `oracle/groups/window_system.c`.
const LOAD_STREAM_BYTES: usize = 6144;
const LOAD_PLANE_BYTES: usize = 64;
const LOAD_SEAM_BYTES: usize = LOAD_PLANE_BYTES * 4;
const LOAD_UNSET_BYTES_FROM_THE_END: usize = 0x378 + 2 + 4 + 4;
const LOAD_UNSET_BYTE_COUNT: usize = 4;
const LOAD_FILE_NAME: &[u8] = b"GAME02.SAV";
const LOAD_MAIN_WINDOW: u32 = 0x4d41_494e;
const LOAD_MENU_HANDLE: i16 = 0x4c;
const NO_FAILING_READ: i16 = -1;
/// One past the most reads a saved game takes: every table counted holds records.
const READS_OF_A_WHOLE_GAME: i16 = 56;

/// Where the game header keeps what the cases set; see `colonization_rules::game`.
const GAME_FLAGS_OFFSET: usize = 2;
const HINT_FLAGS_OFFSET: usize = 6;
const SETTLEMENT_COUNT_OFFSET: usize = 26;
const UNIT_COUNT_OFFSET: usize = 28;
const COLONY_COUNT_OFFSET: usize = 30;
const MOTHER_COUNTRY_OFFSET: usize = 82;
const INDEPENDENCE_FLAG: i16 = 0x0001;
const CHEAT_MENU_FLAG: i16 = 0x2000;

/// The blocks of a saved game between the game header and the map, and after the map, in
/// the order `save_game` writes them, with how many records of each table are counted.
const COLONY_BYTES: usize = 0xca;
const UNIT_BYTES: usize = 0x1c;
const SETTLEMENT_BYTES: usize = 0x12;
const BYTES_BEFORE_THE_COUNTED_TABLES: usize = 0xd0 + 0x18;
const BYTES_AFTER_THE_COUNTED_TABLES: usize =
    0x4f0 + 0x270 + 12 + 8 * 4 + 8 + 3 * 4 + 0x4c + 2 * 16 + 6 * 64 + 8 + 1 + 3 * 8 + 0x80 + 5 * 2;
const BYTES_AFTER_THE_MAP: usize = 2 * 0x10e + 0x20 + 0x20 + 4 + 4 + 2 + 0x378;

/// Land of every kind and arctic: the seams beside water scan the ocean around a square,
/// which may leave the map.
const LAND_AND_ARCTIC_KINDS: u32 = 25;

/// What a saved game made for a case holds.
#[derive(Clone, Copy)]
struct SavedGameShape {
    colony_count: i16,
    unit_count: i16,
    settlement_count: i16,
    width: i16,
    height: i16,
    is_independence_declared: bool,
    hint_flags: Option<i16>,
    /// The planes a game loaded without planes asks for are one block in the oracle.
    are_planes_alike: bool,
}

impl SavedGameShape {
    fn square_count(&self) -> usize {
        (self.width * self.height) as usize
    }
}

fn random_bytes(dice: &mut Dice, count: usize) -> Vec<u8> {
    (0..count).map(|_| dice.roll(0x100) as u8).collect()
}

fn write_word_at(bytes: &mut [u8], offset: usize, word: i16) {
    bytes[offset..offset + 2].copy_from_slice(&word.to_le_bytes());
}

fn saved_game_file(dice: &mut Dice, shape: &SavedGameShape) -> Vec<u8> {
    let mut file = SAVE_MAGIC.to_vec();
    file.push(SAVE_MAGIC_END);
    file.extend(SAVE_VERSION.to_le_bytes());
    file.extend(shape.width.to_le_bytes());
    file.extend(shape.height.to_le_bytes());

    let mut header = random_bytes(dice, GAME_HEADER_BYTES);
    let flags = i16::from_le_bytes([header[GAME_FLAGS_OFFSET], header[GAME_FLAGS_OFFSET + 1]]);
    let flags = if shape.is_independence_declared {
        flags | INDEPENDENCE_FLAG
    } else {
        flags & !INDEPENDENCE_FLAG
    };
    write_word_at(&mut header, GAME_FLAGS_OFFSET, flags);
    if let Some(hint_flags) = shape.hint_flags {
        write_word_at(&mut header, HINT_FLAGS_OFFSET, hint_flags);
    }
    write_word_at(&mut header, SETTLEMENT_COUNT_OFFSET, shape.settlement_count);
    write_word_at(&mut header, UNIT_COUNT_OFFSET, shape.unit_count);
    write_word_at(&mut header, COLONY_COUNT_OFFSET, shape.colony_count);
    write_word_at(&mut header, MOTHER_COUNTRY_OFFSET, dice.roll(4) as i16);
    file.extend(header);

    let counted_bytes = shape.colony_count as usize * COLONY_BYTES
        + shape.unit_count as usize * UNIT_BYTES
        + shape.settlement_count as usize * SETTLEMENT_BYTES;
    let block_bytes =
        BYTES_BEFORE_THE_COUNTED_TABLES + counted_bytes + BYTES_AFTER_THE_COUNTED_TABLES;
    file.extend(random_bytes(dice, block_bytes));

    let terrain: Vec<u8> = (0..shape.square_count())
        .map(|_| dice.roll(LAND_AND_ARCTIC_KINDS) as u8)
        .collect();
    file.extend(&terrain);
    for _ in 1..4 {
        if shape.are_planes_alike {
            file.extend(&terrain);
        } else {
            file.extend(random_bytes(dice, shape.square_count()));
        }
    }
    file.extend(random_bytes(dice, BYTES_AFTER_THE_MAP));
    assert!(
        file.len() <= LOAD_STREAM_BYTES,
        "a saved game of {} bytes",
        file.len()
    );
    file.resize(LOAD_STREAM_BYTES, 0);
    file
}

/// What the map holds before a case's game is loaded.
#[derive(Clone, Copy)]
enum MapBefore {
    OfTheSavedSize,
    OfAnotherSize,
    NotMade,
}

struct LoadCase {
    failing_read: i16,
    file_answer: i16,
    map_bytes: i16,
    width: i16,
    height: i16,
    is_cheat_menu_shown: bool,
    ticks: i32,
    baseline_map_bytes: i16,
    baseline: Vec<u8>,
    stream: Vec<u8>,
}

impl LoadCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for word in [
            self.failing_read,
            self.file_answer,
            self.map_bytes,
            self.width,
            self.height,
            i16::from(self.is_cheat_menu_shown),
        ] {
            bytes.extend(word.to_le_bytes());
        }
        bytes.extend(self.ticks.to_le_bytes());
        bytes.extend(self.baseline_map_bytes.to_le_bytes());
        bytes.extend(&self.baseline);
        bytes.extend(&self.stream);
        bytes
    }
}

/// A game saved again, its bytes gathered.
struct GatheredSave {
    bytes: Vec<u8>,
    ticks: i32,
}

impl FileSystem for GatheredSave {
    fn open_file(&mut self, _: &[u8], _: &mut DiskFile) -> i16 {
        unreachable!("saving a game opens no file")
    }

    fn create_file(&mut self, _: &[u8], file: &mut DiskFile) -> i16 {
        *file = DiskFile::default();
        1
    }

    fn close_file(&mut self, file: &mut DiskFile) -> i16 {
        *file = DiskFile::default();
        1
    }

    fn read_file(&mut self, _: &DiskFile, _: &mut [u8]) -> i16 {
        unreachable!("saving a game reads nothing")
    }

    fn write_file(&mut self, _: &DiskFile, bytes: &[u8]) -> i16 {
        self.bytes.extend(bytes);
        1
    }

    fn seek_file(&mut self, _: &DiskFile, _: i32) -> i16 {
        unreachable!("saving a game moves in no file")
    }

    fn file_size(&mut self, _: &DiskFile) -> i32 {
        unreachable!("saving a game sizes no file")
    }

    fn read_text_line(&mut self, _: &DiskFile, _: &mut [u8], _: i16) -> i16 {
        unreachable!("saving a game reads no line")
    }
}

impl TickClock for GatheredSave {
    fn ticks(&mut self) -> i32 {
        self.ticks
    }
}

fn set_up_the_loaded_map(game: &mut Game, map_bytes: i16) {
    game.map_bytes = u32::from(map_bytes as u16);
    game.seam_block = Some((0..LOAD_SEAM_BYTES).map(|place| place as u8).collect());
    game.steps.side_column_steps = SIDE_COLUMN_STEPS;
    game.steps.side_row_steps = SIDE_ROW_STEPS;
}

fn reading_from(file: &[u8], failing_read: i16) -> Option<ReadScript> {
    Some(ReadScript {
        bytes: file.to_vec(),
        failing_read,
        ..ReadScript::default()
    })
}

fn load_case_outcome(case: &LoadCase) -> Vec<u8> {
    let mut game = Game::blank();
    game.main_window = Screen {
        window: WindowRef(LOAD_MAIN_WINDOW),
        ..Screen::default()
    };
    let main_event_window = EventWindow {
        menu: FarPointer(0x1108_0002),
        ..EventWindow::NOT_RUNNING
    };
    let menu_owner = Menu {
        handle: LOAD_MENU_HANDLE,
    };
    let mut system = quiet_system();
    system.answer = case.ticks as u32;
    game.map = MapPlanes::with_byte_count(LOAD_PLANE_BYTES);
    set_up_the_loaded_map(&mut game, case.baseline_map_bytes);
    system.files = NotedFileCalls {
        answer: 1,
        script: reading_from(&case.baseline, NO_FAILING_READ),
        ..NotedFileCalls::default()
    };
    let baseline_result = load_game_file(
        &mut game,
        &mut system,
        &menu_owner,
        &main_event_window,
        LOAD_FILE_NAME,
    );
    assert_eq!(baseline_result, 0, "the baseline game loads");

    set_up_the_loaded_map(&mut game, case.map_bytes);
    game.map_size = MapSize {
        width: case.width,
        height: case.height,
    };
    let flags = i16::from_le_bytes([
        game.header.0[GAME_FLAGS_OFFSET],
        game.header.0[GAME_FLAGS_OFFSET + 1],
    ]);
    let flags = if case.is_cheat_menu_shown {
        flags | CHEAT_MENU_FLAG
    } else {
        flags & !CHEAT_MENU_FLAG
    };
    write_word_at(&mut game.header.0, GAME_FLAGS_OFFSET, flags);
    system.calls.clear();
    system.cd_closings = 0;
    system.files = NotedFileCalls {
        answer: i32::from(case.file_answer),
        script: reading_from(&case.stream, case.failing_read),
        ..NotedFileCalls::default()
    };
    let result = load_game_file(
        &mut game,
        &mut system,
        &menu_owner,
        &main_event_window,
        LOAD_FILE_NAME,
    );

    let mut outcome = result.to_le_bytes().to_vec();
    extend_with_calls(&mut outcome, &system);
    system.files.extend_with_noted(&mut outcome);
    let reads_asked = system
        .files
        .script
        .as_ref()
        .map_or(0, |script| script.reads_asked);
    outcome.extend(reads_asked.to_le_bytes());
    outcome.extend(game.map_size.width.to_le_bytes());
    outcome.extend(game.map_size.height.to_le_bytes());
    outcome.extend(game.map_bytes.to_le_bytes());
    for switch in [
        game.background_music_on,
        game.event_music_on,
        game.sound_effects_on,
        i16::from(game.is_game_disc_in_drive),
        system.cd_closings,
    ] {
        outcome.extend(switch.to_le_bytes());
    }
    outcome.extend(game.nation_colours);
    outcome.extend(game.random.state.to_le_bytes());
    let mut seams = game
        .seam_block
        .clone()
        .expect("the cases keep a seam block");
    seams.resize(LOAD_SEAM_BYTES, 0);
    outcome.extend(seams);
    extend_with_the_game_saved_again(&mut outcome, &mut game, case.ticks);
    outcome
}

fn extend_with_the_game_saved_again(outcome: &mut Vec<u8>, game: &mut Game, ticks: i32) {
    let mut gathered = GatheredSave {
        bytes: Vec::new(),
        ticks,
    };
    save_game(game, &mut gathered, LOAD_FILE_NAME);
    let mut saved = gathered.bytes;
    let written = saved.len();
    if (LOAD_UNSET_BYTES_FROM_THE_END..=LOAD_STREAM_BYTES).contains(&written) {
        let unset = written - LOAD_UNSET_BYTES_FROM_THE_END;
        saved[unset..unset + LOAD_UNSET_BYTE_COUNT].fill(0);
    }
    saved.resize(LOAD_STREAM_BYTES, 0);
    outcome.extend((written as i32).to_le_bytes());
    outcome.extend(saved);
}

const BASELINE_SHAPE: SavedGameShape = SavedGameShape {
    colony_count: 4,
    unit_count: 4,
    settlement_count: 4,
    width: 8,
    height: 8,
    is_independence_declared: false,
    hint_flags: None,
    are_planes_alike: false,
};

fn load_case(
    dice: &mut Dice,
    shape: SavedGameShape,
    map_before: MapBefore,
    failing_read: i16,
) -> LoadCase {
    let square_count = shape.width * shape.height;
    let (map_bytes, shape) = match map_before {
        MapBefore::OfTheSavedSize => (square_count, shape),
        MapBefore::OfAnotherSize if square_count == LOAD_PLANE_BYTES as i16 => {
            (square_count - 1, shape)
        }
        MapBefore::OfAnotherSize => (square_count + 1, shape),
        MapBefore::NotMade => (
            0,
            SavedGameShape {
                are_planes_alike: true,
                ..shape
            },
        ),
    };
    LoadCase {
        failing_read,
        file_answer: 1,
        map_bytes,
        width: 3,
        height: 2,
        is_cheat_menu_shown: dice.one_in(2),
        ticks: dice.roll(0x8000) as i32 * 0x1_0001,
        baseline_map_bytes: BASELINE_SHAPE.square_count() as i16,
        baseline: saved_game_file(dice, &BASELINE_SHAPE),
        stream: saved_game_file(dice, &shape),
    }
}

fn assert_loaded_as_the_original(cases: &[LoadCase]) {
    let oracle_input: Vec<u8> = cases.iter().flat_map(LoadCase::oracle_input).collect();
    let ported_results: Vec<u8> = cases.iter().flat_map(load_case_outcome).collect();
    assert_matches_original("load_game_file", &oracle_input, &ported_results);
}

const LOADED_SIZES: [(i16, i16); 5] = [(8, 8), (5, 6), (1, 1), (0, 4), (3, 7)];
const LOADED_COUNTS: [(i16, i16, i16); 4] = [(0, 0, 0), (1, 4, 2), (4, 1, 0), (3, 0, 4)];

/// Games of every map size and count of records, over a map of their size, of another and
/// none; with independence declared and not; with every sound switched on, none and each.
#[test]
fn load_game_file_matches_the_original() {
    const HINT_FLAGS: [Option<i16>; 6] = [None, Some(0), Some(0xe), Some(2), Some(-1), Some(0xc)];

    let mut dice = Dice(0x10ad);
    let mut cases = Vec::new();
    for (width, height) in LOADED_SIZES {
        for (colony_count, unit_count, settlement_count) in LOADED_COUNTS {
            for map_before in [
                MapBefore::OfTheSavedSize,
                MapBefore::OfAnotherSize,
                MapBefore::NotMade,
            ] {
                let shape = SavedGameShape {
                    colony_count,
                    unit_count,
                    settlement_count,
                    width,
                    height,
                    is_independence_declared: dice.one_in(2),
                    hint_flags: HINT_FLAGS[dice.roll(HINT_FLAGS.len() as u32) as usize],
                    are_planes_alike: false,
                };
                cases.push(load_case(&mut dice, shape, map_before, NO_FAILING_READ));
            }
        }
    }
    assert_loaded_as_the_original(&cases);
}

/// Each read failing in turn, over a map of the saved size and over none, so that the
/// planes made are given up again.
#[test]
fn load_game_file_stops_at_a_failed_read_as_the_original() {
    let mut dice = Dice(0xfa11);
    let shape = SavedGameShape {
        colony_count: 2,
        unit_count: 3,
        settlement_count: 1,
        width: 5,
        height: 6,
        is_independence_declared: true,
        hint_flags: None,
        are_planes_alike: false,
    };
    let mut cases = Vec::new();
    for map_before in [MapBefore::OfTheSavedSize, MapBefore::NotMade] {
        for failing_read in 0..=READS_OF_A_WHOLE_GAME {
            cases.push(load_case(&mut dice, shape, map_before, failing_read));
        }
    }
    assert_loaded_as_the_original(&cases);
}

/// Files that do not open, or that open with an answer other than one; names that differ
/// in each letter, in the zero byte after them and in the byte after that; versions
/// before, after and far from the game's.
#[test]
fn load_game_file_refuses_files_as_the_original() {
    const MAGIC_BYTES: usize = 10;
    const VERSION_OFFSET: usize = MAGIC_BYTES;
    let mut dice = Dice(0xbad0);
    let shape = SavedGameShape {
        colony_count: 1,
        unit_count: 1,
        settlement_count: 1,
        width: 8,
        height: 8,
        is_independence_declared: false,
        hint_flags: None,
        are_planes_alike: false,
    };
    let mut cases = Vec::new();
    for file_answer in [0, 2, -1] {
        for map_before in [MapBefore::OfTheSavedSize, MapBefore::NotMade] {
            let mut case = load_case(&mut dice, shape, map_before, NO_FAILING_READ);
            case.file_answer = file_answer;
            cases.push(case);
        }
    }
    for changed_byte in 0..MAGIC_BYTES {
        let mut case = load_case(&mut dice, shape, MapBefore::NotMade, NO_FAILING_READ);
        case.stream[changed_byte] ^= 0x20;
        cases.push(case);
    }
    for version in [0x48i16, 0x4a, 0, -0x7fff, 0x149, 0x7f49] {
        for map_before in [MapBefore::OfTheSavedSize, MapBefore::NotMade] {
            let mut case = load_case(&mut dice, shape, map_before, NO_FAILING_READ);
            write_word_at(&mut case.stream, VERSION_OFFSET, version);
            cases.push(case);
        }
    }
    assert_loaded_as_the_original(&cases);
}

/// Matches the HallOfFame runner of `oracle/groups/window_system.c`.
const FAME_FILE_BYTES: usize = 5 * FAME_ENTRY_BYTES;
const FAME_DIFFICULTY_WORDS: i16 = 40;
const FAME_ADJECTIVES: i16 = 50;

/// A game in the table, laid out as the record is.
struct FamedGame {
    name: &'static [u8],
    nation: i16,
    is_independence_declared: i16,
    is_independence_granted: i16,
    year: i16,
    season: i16,
    difficulty: i16,
    raw_score: i16,
    rating: i16,
    rank: i16,
}

impl FamedGame {
    fn entry(&self) -> FameEntry {
        let mut bytes = [0u8; FAME_ENTRY_BYTES];
        bytes[..self.name.len()].copy_from_slice(self.name);
        let numbers = [
            self.nation,
            self.is_independence_declared,
            self.is_independence_granted,
            self.year,
            self.season,
            self.difficulty,
            self.raw_score,
            self.rating,
            self.rank,
        ];
        for (number, place) in numbers.iter().zip((0x18..).step_by(2)) {
            bytes[place..place + 2].copy_from_slice(&number.to_le_bytes());
        }
        FameEntry(bytes)
    }
}

/// A name that fills its field, so that the nation after it is read as one more letter.
const NAME_WITHOUT_END: &[u8] = b"Abcdefghijklmnopqrstuvwx";

/// Games of each European nation, declared, granted and neither, at each level, with scores
/// below nought and past a byte, and one name read on into its nation.
const FAMED_GAMES: [FamedGame; 5] = [
    FamedGame {
        name: b"Ada",
        nation: 0,
        is_independence_declared: 1,
        is_independence_granted: 1,
        year: 1776,
        season: 1,
        difficulty: 4,
        raw_score: 3000,
        rating: 95,
        rank: 0x1234,
    },
    FamedGame {
        name: NAME_WITHOUT_END,
        nation: 2,
        is_independence_declared: 1,
        is_independence_granted: 0,
        year: 1650,
        season: 0,
        difficulty: 3,
        raw_score: -5,
        rating: 60,
        rank: -1,
    },
    FamedGame {
        name: b"Bo",
        nation: 1,
        is_independence_declared: 0,
        is_independence_granted: 0,
        year: 1850,
        season: 1,
        difficulty: 0,
        raw_score: 256,
        rating: 60,
        rank: 7,
    },
    FamedGame {
        name: b"Cy",
        nation: 3,
        is_independence_declared: 0,
        is_independence_granted: 1,
        year: 1492,
        season: 0,
        difficulty: 2,
        raw_score: 0,
        rating: 10,
        rank: 0,
    },
    FamedGame {
        name: b"Di",
        nation: 3,
        is_independence_declared: 2,
        is_independence_granted: 0,
        year: -1,
        season: 1,
        difficulty: 1,
        raw_score: i16::MAX,
        rating: 0,
        rank: 3,
    },
];

/// The file of a full table, and of one whose second and last places are empty.
fn fame_files() -> [[u8; FAME_FILE_BYTES]; 2] {
    const EMPTY_PLACES: [usize; 2] = [1, 4];
    let mut full = [0u8; FAME_FILE_BYTES];
    let mut sparse = [0u8; FAME_FILE_BYTES];
    for (place, game) in FAMED_GAMES.iter().enumerate() {
        let entry = game.entry();
        let bytes = place * FAME_ENTRY_BYTES..(place + 1) * FAME_ENTRY_BYTES;
        full[bytes.clone()].copy_from_slice(&entry.0);
        let mut sparse_entry = entry;
        if EMPTY_PLACES.contains(&place) {
            sparse_entry.0[0] = 0;
            sparse_entry.0[0x18..0x1a].copy_from_slice(&(-1i16).to_le_bytes());
        }
        sparse[bytes].copy_from_slice(&sparse_entry.0);
    }
    [full, sparse]
}

/// Entries rated above every game, equal to one, between two, and below every game.
const NEW_ENTRIES: [FamedGame; 4] = [
    FamedGame {
        name: b"New",
        nation: 1,
        is_independence_declared: 1,
        is_independence_granted: 1,
        year: 1800,
        season: 0,
        difficulty: 4,
        raw_score: 4000,
        rating: 100,
        rank: 0x55,
    },
    FamedGame {
        name: b"Ev",
        nation: 0,
        is_independence_declared: 0,
        is_independence_granted: 0,
        year: 1700,
        season: 1,
        difficulty: 2,
        raw_score: 100,
        rating: 60,
        rank: 0x66,
    },
    FamedGame {
        name: b"Fay",
        nation: 2,
        is_independence_declared: 1,
        is_independence_granted: 0,
        year: 1777,
        season: 0,
        difficulty: 1,
        raw_score: 50,
        rating: 30,
        rank: 0x77,
    },
    FamedGame {
        name: b"Gus",
        nation: 3,
        is_independence_declared: 0,
        is_independence_granted: 0,
        year: 1600,
        season: 1,
        difficulty: 0,
        raw_score: -100,
        rating: -2,
        rank: 0x88,
    },
];

/// One showing of the hall of fame, as a case gives it.
struct FameShowing {
    file_answer: i32,
    failing_read: i16,
    failing_read_fills: bool,
    file: [u8; FAME_FILE_BYTES],
    entry: Option<FameEntry>,
    show: i8,
    has_backdrop: bool,
    main_window: u32,
    backdrop_window: u32,
    font: (i16, i16),
    picture: (i16, i16),
    answer: u32,
}

impl FameShowing {
    fn extend_case(&self, bytes: &mut Vec<u8>) {
        bytes.extend(self.file_answer.to_le_bytes());
        bytes.extend(self.failing_read.to_le_bytes());
        bytes.push(u8::from(self.failing_read_fills));
        bytes.extend(self.file);
        bytes.push(u8::from(self.entry.is_some()));
        bytes.extend(self.entry.map_or([0; FAME_ENTRY_BYTES], |entry| entry.0));
        bytes.push(self.show as u8);
        bytes.push(u8::from(self.has_backdrop));
        bytes.extend(self.main_window.to_le_bytes());
        bytes.extend(self.backdrop_window.to_le_bytes());
        for number in [self.font.0, self.font.1, self.picture.0, self.picture.1] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.extend(self.answer.to_le_bytes());
    }

    fn game(&self) -> Game {
        let mut game = DrawnCase::PLAIN.game();
        let font_with = |handle| Font {
            handle,
            height: self.font.1,
        };
        game.fonts.small = font_with(self.font.0);
        game.fonts.report = font_with(self.font.0 + 2);
        for (place, word) in game.misc_words.iter_mut().enumerate() {
            *word = place as i16 % STORED_TEXTS;
        }
        for (level, word) in game.difficulty_words.iter_mut().enumerate() {
            *word = FAME_DIFFICULTY_WORDS + level as i16;
        }
        for (nation, word) in game.nation_adjectives.iter_mut().enumerate() {
            *word = FAME_ADJECTIVES + nation as i16;
        }
        game.main_window = Screen {
            window: WindowRef(self.main_window),
            ..Screen::default()
        };
        if self.has_backdrop {
            game.backdrop_window = BACKDROP_OBJECT;
            game.backdrop = Some(EventWindowParts {
                screen: Screen {
                    window: WindowRef(self.backdrop_window),
                    ..Screen::default()
                },
                table: EventTable::EMPTY,
                events: EventWindow::NOT_RUNNING,
            });
        }
        game
    }

    fn ported_answer(&self, show_fame: ShowFame) -> Vec<u8> {
        let mut game = self.game();
        let mut system = noting_system(self.answer);
        system.desktop = Rect::default();
        system.pair = self.picture;
        system.files = NotedFileCalls {
            answer: self.file_answer,
            script: Some(ReadScript {
                bytes: self.file.to_vec(),
                failing_read: self.failing_read,
                failing_read_fills: self.failing_read_fills,
                ..ReadScript::default()
            }),
            ..NotedFileCalls::default()
        };
        show_fame(
            &mut game,
            &mut system,
            &Controls::default(),
            self.entry.as_ref(),
            self.show,
        );
        let mut answer = Vec::new();
        let mut written = system.files.written.clone();
        answer.extend((written.len() as i32).to_le_bytes());
        written.resize(FAME_FILE_BYTES, 0);
        answer.extend(&written[..FAME_FILE_BYTES]);
        system.files.extend_with_noted(&mut answer);
        extend_with_calls(&mut answer, &system);
        answer
    }
}

/// Files that open (also when only the low byte of the answer says so) and read, that open
/// and fail to read, with and without the read filling its bytes, and that do not open (also when only the low byte says so), so that
/// the table is also made anew or not; full and sparse tables; no entry, and entries
/// landing first, after an equal rating, between games and below the table; shown over
/// the main window, over an open backdrop because one is open, and because the table is
/// to be shown, with `show` both one and below nought. The table is never shown over a
/// backdrop that is not open, where the original reads through a null pointer; and no
/// game in it is of a tribe, as only a European power's games are put there.
type ShowFame = fn(&mut Game, &mut NotingSystem, &Controls, Option<&FameEntry>, i8);

fn assert_fame_shown_as_the_original(routine: &str, show_fame: ShowFame) {
    const FILE_ANSWERS: [i32; 5] = [1, 0x101, 2, 0, 0x100];
    const OWNERS: [(i8, bool); 4] = [(0, false), (0, true), (1, true), (-1, true)];
    let files = fame_files();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut variant = 0;
    for file_answer in FILE_ANSWERS {
        for (failing_read, failing_read_fills) in [(-1, false), (0, false), (0, true)] {
            for entry in [None].into_iter().chain(NEW_ENTRIES.iter().map(Some)) {
                for (show, has_backdrop) in OWNERS {
                    variant += 1;
                    let showing = FameShowing {
                        file_answer,
                        failing_read,
                        failing_read_fills,
                        file: cycled(&files, variant),
                        entry: entry.map(FamedGame::entry),
                        show,
                        has_backdrop,
                        main_window: cycled(&WINDOWS, variant),
                        backdrop_window: cycled(&WINDOWS, variant + 1),
                        font: cycled(&[(0x30, 8), (0x7ffd, 12), (-1, 0)], variant),
                        picture: cycled(&[(640, 480), (0, 0), (-3, 7)], variant + 1),
                        answer: cycled(&[1, 2, 3], variant),
                    };
                    showing.extend_case(&mut oracle_input);
                    ported_results.extend(showing.ported_answer(show_fame));
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn hall_of_fame_matches_the_original() {
    assert_fame_shown_as_the_original("HallOfFame", hall_of_fame);
}

/// The cases of `HallOfFame`, of which the routine is given nothing.
#[test]
fn show_hall_of_fame_matches_the_original() {
    assert_fame_shown_as_the_original("ShowHallOfFame", |game, system, controls, _, _| {
        show_hall_of_fame(game, system, controls);
    });
}

/// The cases of `HallOfFame`, of which the routine is given only the entry.
#[test]
fn hall_of_fame_with_entry_matches_the_original() {
    assert_fame_shown_as_the_original(
        "hall_of_fame_with_entry",
        |game, system, controls, entry, _| {
            hall_of_fame_with_entry(game, system, controls, entry);
        },
    );
}

/// Matches `oracle/groups/window_system.c`.
const KING_NATION_NAMES: i16 = 20;

/// Which of a window's handlers of a left click, a right click and a key after it send the
/// window away, a bit each, as the oracle's runner of KingRoom notes it.
fn sends_away_on_click_or_key(table: &EventTable) -> i16 {
    let handlers = table.handlers;
    i16::from(handlers[Event::LeftClick as usize] == SET_DONE_FLAG_1008_B362)
        | i16::from(handlers[Event::RightClick as usize] == SET_DONE_FLAG_1008_B362) << 1
        | i16::from(handlers[Event::KeyDownAfter as usize] == SET_DONE_FLAG_1008_B37C) << 2
}

type KingSpeaker = fn(&mut Game, &mut NotingSystem, i16, i16);

fn speak_in_the_kings_room(game: &mut Game, system: &mut NotingSystem, scene: i16, mode: i16) {
    king_room(game, system, &Controls::default(), scene, mode);
}

/// A case of KingRoom, as `oracle/groups/window_system.c` reads it.
struct KingCase {
    scene: i16,
    mode: i16,
    nation: i16,
    has_backdrop: bool,
    event_music: bool,
    is_game_disc_in_drive: bool,
    main_window: u32,
    backdrop_window: u32,
    draw_color: u8,
    answer: u32,
}

impl KingCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for number in [self.scene, self.mode, self.nation] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.push(u8::from(self.has_backdrop));
        bytes.push(u8::from(self.event_music));
        bytes.push(u8::from(self.is_game_disc_in_drive));
        bytes.extend(self.main_window.to_le_bytes());
        bytes.extend(self.backdrop_window.to_le_bytes());
        bytes.push(self.draw_color);
        bytes.extend(self.answer.to_le_bytes());
        bytes
    }

    fn game(&self) -> Game {
        let mut game = DrawnCase::PLAIN.game();
        for (nation, name) in game.nation_names.iter_mut().enumerate() {
            *name = KING_NATION_NAMES + nation as i16;
        }
        game.header.0[HEADER_PLAYER_NATION_OFFSET..HEADER_PLAYER_NATION_OFFSET + 2]
            .copy_from_slice(&self.nation.to_le_bytes());
        game.draw_color = self.draw_color;
        game.is_dialog_done = true;
        game.background_music_on = 0;
        game.event_music_on = i16::from(self.event_music);
        game.sound_effects_on = 0;
        game.is_game_disc_in_drive = self.is_game_disc_in_drive;
        game.main_window = Screen {
            window: WindowRef(self.main_window),
            ..Screen::default()
        };
        if self.has_backdrop {
            game.backdrop_window = BACKDROP_OBJECT;
            game.backdrop = Some(EventWindowParts {
                screen: Screen {
                    window: WindowRef(self.backdrop_window),
                    ..Screen::default()
                },
                table: EventTable::EMPTY,
                events: EventWindow::NOT_RUNNING,
            });
        }
        game
    }

    fn ported_answer(&self, speak: KingSpeaker) -> Vec<u8> {
        let mut game = self.game();
        let mut system = noting_system(self.answer);
        system.pair = (640, 480);
        speak(&mut game, &mut system, self.scene, self.mode);
        let mut answer = Vec::new();
        for number in [
            i16::from(game.is_dialog_done),
            i16::from(game.is_game_disc_in_drive),
            system.disc.player_calls,
        ] {
            answer.extend(number.to_le_bytes());
        }
        extend_with_calls(&mut answer, &system);
        answer
    }
}

/// The viceroy's speech, the lost war's with the mode nought, two and below nought, and the
/// won war's with the scene nought, two and below nought, to each of the four European
/// powers; over the main window and over a backdrop; with the music of events switched on
/// and off, and the game's disc in the drive and not; and the window sent away after one,
/// two and three tasks. The windows and the colour drawn with differ from case to case.
///
/// Left out: other nations, which KingRoom refuses. Not seen: when the sprite is let go
/// of, of which the system notes nothing; and the backdrop's handlers set as the window
/// opens, which only a task handled while the speech is written would call, and the runner
/// handles none then.
fn king_cases() -> Vec<KingCase> {
    const SPEECHES: [(i16, i16); 7] = [(1, 1), (1, 0), (1, 2), (1, -1), (0, 1), (2, 1), (-1, 0)];
    let mut cases = Vec::new();
    let mut variant = 0;
    for (scene, mode) in SPEECHES {
        for nation in 0..4 {
            for has_backdrop in [false, true] {
                for (event_music, is_game_disc_in_drive) in
                    [(false, false), (true, false), (true, true), (false, true)]
                {
                    variant += 1;
                    cases.push(KingCase {
                        scene,
                        mode,
                        nation,
                        has_backdrop,
                        event_music,
                        is_game_disc_in_drive,
                        main_window: cycled(&WINDOWS, variant),
                        backdrop_window: cycled(&WINDOWS, variant + 1),
                        draw_color: (variant * 37) as u8,
                        answer: cycled(&[1, 2, 3], variant),
                    });
                }
            }
        }
    }
    cases
}

#[test]
fn king_room_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in king_cases() {
        oracle_input.extend(case.oracle_input());
        ported_results.extend(case.ported_answer(speak_in_the_kings_room));
    }
    assert_matches_original("KingRoom", &oracle_input, &ported_results);
}

/// The cases of KingRoom, whose scene and mode KingHowdy is not given.
#[test]
fn king_howdy_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in king_cases() {
        oracle_input.extend(case.oracle_input());
        ported_results.extend(case.ported_answer(|game, system, _, _| {
            king_howdy(game, system, &Controls::default());
        }));
    }
    assert_matches_original("KingHowdy", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "KingRoom adds the scene to a name it never set for nation 4")]
fn king_room_refuses_a_nation_past_the_european_powers() {
    let case = KingCase {
        nation: 4,
        ..king_cases().remove(0)
    };
    case.ported_answer(speak_in_the_kings_room);
}

/// The one call the routine makes. Which port the picture goes into is the caller's to
/// give, so only the call is compared.
#[test]
fn europe_win_load_europe_matches_the_original() {
    let mut system = noting_system(0);
    let mut europe_picture = Port::default();
    europe_win_load_europe(&mut system, &mut europe_picture);
    let mut ported_results = Vec::new();
    extend_with_calls(&mut ported_results, &system);
    assert_matches_original("EuropeWin_LoadEurope", &[0], &ported_results);
}

/// Matches the runner of ColonyWin_LoadColony in `oracle/groups/window_system.c`.
const ROUTE_PANEL_LEFT: i16 = 0x180;
const BACKGROUND_TILE_LEFT: i16 = 0x17f;

/// Bottom pictures of their own size, of no size, of a size below nought across, and of
/// sizes whose place under the halves passes the greatest 16-bit number. The calls are
/// compared a stretch at a time.
#[test]
fn colony_win_load_colony_matches_the_original() {
    const PICTURES: [(i16, i16); 5] = [(640, 96), (0, 0), (-3, 7), (5, 0x7f00), (0x7fff, -1)];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for picture in PICTURES {
        for first_call_noted in [0, NOTED_CALLS] {
            for number in [picture.0, picture.1, first_call_noted as i16] {
                oracle_input.extend(number.to_le_bytes());
            }
            let mut game = Game::blank();
            game.route_panel_sprite.bounds.left = ROUTE_PANEL_LEFT;
            game.background_tile.bounds.left = BACKGROUND_TILE_LEFT;
            let mut system = noting_system(0);
            system.pair = picture;
            let mut backdrop = Port::default();
            colony_win_load_colony(&game, &mut system, &mut backdrop);
            system
                .calls
                .drain(..first_call_noted.min(system.calls.len()));
            system.calls.truncate(NOTED_CALLS);
            extend_with_calls(&mut ported_results, &system);
        }
    }
    assert_matches_original("ColonyWin_LoadColony", &oracle_input, &ported_results);
}

/// Each scroll of the title band, in every state of the opening from its making to past its
/// last scene, on two windows.
///
/// Left out: scrolls below -0x7000, as for Opening_RefreshUpdatePort.
#[test]
fn opening_do_pan_matches_the_original() {
    let cases: Vec<DrawnCase> = REFRESH_SCROLLS
        .iter()
        .flat_map(|scroll| OPENING_STATES.map(|state| (*scroll, state)))
        .enumerate()
        .map(|(number, (scroll, state))| DrawnCase {
            numbers: [scroll, state, 0, 0, 0, 0],
            ..drawn_windows()[number % 2]
        })
        .collect();
    assert_drawn_with_more_as_the_original("Opening_DoPan", &cases, |case, _, system| {
        let mut opening = Opening {
            screen: Screen {
                window: WindowRef(case.window),
                ..Screen::default()
            },
            scene: Port {
                window: WindowRef(case.surface),
                ..Port::default()
            },
            scroll: case.numbers[0],
            state: case.numbers[1],
            ..blank_opening()
        };
        opening_do_pan(&mut opening, system);
        ([opening.scroll, 0], Vec::new())
    });
}

/// Areas of what is behind the ship and of the ship on the scene, at and away from the
/// origin, empty and turned inside out, on two windows.
#[test]
fn opening_un_do_ship_matches_the_original() {
    const AREAS: [[i16; 4]; 4] = [
        [0, 0, 0x30, 0x20],
        [0x1e0, 0x9f, 0x214, 0xc3],
        [5, 5, 5, 5],
        [-0x10, 0x7fff, -0x7fff, 3],
    ];
    let mut cases = Vec::new();
    for (number, behind) in AREAS.into_iter().enumerate() {
        for ship in AREAS {
            let mut more = [0; 10];
            more[..4].copy_from_slice(&behind);
            more[4..8].copy_from_slice(&ship);
            cases.push(DrawnCase {
                more,
                ..drawn_windows()[number % 2]
            });
        }
    }
    assert_drawn_with_more_as_the_original("Opening_UnDoShip", &cases, |case, _, system| {
        let area = |edges: &[i16]| Rect {
            left: edges[0],
            top: edges[1],
            right: edges[2],
            bottom: edges[3],
        };
        let opening = Opening {
            scene: Port {
                window: WindowRef(case.window),
                ..Port::default()
            },
            behind_ship: Port {
                window: WindowRef(case.surface),
                ..Port::default()
            },
            behind_ship_area: area(&case.more[..4]),
            ship_area: area(&case.more[4..8]),
            ..blank_opening()
        };
        opening_un_do_ship(&opening, system);
        ([0, 0], Vec::new())
    });
}

/// Matches the runner of Opening_DoCredits and Opening_UnDoCredits in
/// `oracle/groups/window_system.c`.
const CREDIT_BANNER_PICTURE: i16 = 0x900;
const CREDITS_SCREEN_BITS: u32 = 0x10101;
const CREDIT_CUES: [CreditCue; 5] = [
    CreditCue {
        start: 0x10,
        end: 0x30,
    },
    CreditCue {
        start: 0x30,
        end: 0x30,
    },
    CreditCue {
        start: -0x20,
        end: 0x7fff,
    },
    CreditCue {
        start: END_OF_CREDITS,
        end: 0x10,
    },
    CreditCue {
        start: 0x500,
        end: END_OF_CREDITS,
    },
];

/// Each credit counted to, not shown, shown and with other marks, at scrolls that are and
/// are not each credit's start and end, on two windows.
///
/// Left out: credits past those listed, which the routines refuse.
fn credit_cases() -> Vec<DrawnCase> {
    const SCROLLS: [i16; 7] = [0x10, 0x30, -0x20, 0x7fff, -1, 0x500, 0x11];
    let mut more = [0; 10];
    for (place, cue) in CREDIT_CUES.iter().enumerate() {
        more[2 * place] = cue.start;
        more[2 * place + 1] = cue.end;
    }
    let mut cases = Vec::new();
    for index in 0..CREDIT_CUES.len() as i16 {
        for shown in [0, 1, 2, -1] {
            for scroll in SCROLLS {
                cases.push(DrawnCase {
                    numbers: [scroll, index, shown, 0, 0, 0],
                    more,
                    ..drawn_windows()[cases.len() % 2]
                });
            }
        }
    }
    cases
}

fn assert_credits_shown_as_the_original(routine: &str, show: fn(&mut Opening, &mut NotingSystem)) {
    assert_drawn_with_more_as_the_original(routine, &credit_cases(), |case, _, system| {
        let mut opening = Opening {
            window: Port {
                window: WindowRef(case.window),
                ..Port::default()
            },
            screen: Screen {
                window: WindowRef(case.window ^ CREDITS_SCREEN_BITS),
                ..Screen::default()
            },
            scene: Port {
                window: WindowRef(case.surface),
                ..Port::default()
            },
            credit_cues: CREDIT_CUES.to_vec(),
            scroll: case.numbers[0],
            credit_index: case.numbers[1],
            credit_shown: case.numbers[2] as i8,
            ..blank_opening()
        };
        number_pictures(&mut opening.credit_banners, CREDIT_BANNER_PICTURE);
        show(&mut opening, system);
        (
            [opening.credit_index, i16::from(opening.credit_shown)],
            Vec::new(),
        )
    });
}

#[test]
fn opening_do_credits_matches_the_original() {
    assert_credits_shown_as_the_original("Opening_DoCredits", opening_do_credits);
}

#[test]
fn opening_un_do_credits_matches_the_original() {
    assert_credits_shown_as_the_original("Opening_UnDoCredits", opening_un_do_credits);
}

#[test]
#[should_panic(expected = "Opening_DoCredits reads credit 5 of the 5 the game lists")]
fn opening_do_credits_refuses_a_credit_past_those_listed() {
    let mut opening = Opening {
        credit_cues: CREDIT_CUES.to_vec(),
        credit_index: 5,
        ..blank_opening()
    };
    opening_do_credits(&mut opening, &mut noting_system(0));
}

/// Matches the runner of Opening_DoShip in `oracle/groups/window_system.c`.
const SAILING_PICTURE: i16 = 0xa00;
const STOPPING_PICTURE: i16 = 0xb00;
const ANCHORED_PICTURE: i16 = 0xc00;
const LOGO_PICTURE: i16 = 0xd00;
const BEHIND_SHIP_BITS: u32 = 0x20202;
const SHIP_PATHS: [[i16; 6]; 3] = [
    [10, 20, 12, 22, -1, 0],
    [0x100, 0x50, 0x102, 0x51, 0x104, 0x52],
    [-5, 3, 7, -8, 0, 0],
];

/// Each frame is 10 to 14 wide and 6 to 8 high, with its hot spot -1 to 2 across and 0 to 2
/// down.
fn shape_ship_frames(frames: &mut [Sprite], first_number: i16) {
    number_pictures(frames, first_number);
    for (frame, sprite) in frames.iter_mut().enumerate() {
        let frame = frame as i16;
        sprite.bounds.right = first_number + frame + 10 + frame % 5;
        sprite.bounds.bottom = 6 + frame % 3;
        sprite.area.right = frame % 4 - 1;
        sprite.area.bottom = frame % 3;
    }
}

fn ship_case(numbers: [i16; 6], path: [i16; 6], deadline: i32, ticks: i32) -> DrawnCase {
    let mut more = [0; 10];
    more[..6].copy_from_slice(&path);
    more[6] = deadline as i16;
    more[7] = (deadline >> 16) as i16;
    more[8] = ticks as i16;
    more[9] = (ticks >> 16) as i16;
    DrawnCase {
        numbers,
        more,
        ..DrawnCase::PLAIN
    }
}

/// The ship sailing in each of its frames from each place on each path that has a place
/// before and after it to read, stopping in each of its frames and lying at anchor in each
/// of its frames with and without the tune played, at two places; the title screen put up
/// on two windows from two random states; and the deadline not reached, reached and passed,
/// and states the routine does nothing in.
///
/// Left out: frames past those of each part of the voyage, and places on the path before
/// the first or past the last, which the routine refuses.
fn ship_cases() -> Vec<DrawnCase> {
    const SCROLLS: [i16; 5] = [-1, 0, 1, 2, 3];
    const STOPPED_AT: [[i16; 2]; 2] = [[0x20, 0x40], [-3, 0x7f00]];
    let mut cases = Vec::new();
    for path in SHIP_PATHS {
        for scroll in SCROLLS {
            for frame in 0..SAILING_FRAMES as i16 {
                cases.push(ship_case([scroll, frame, 0, 0, 0, 0], path, 0, 0));
            }
        }
    }
    for [x, y] in STOPPED_AT {
        for frame in 0..STOPPING_FRAMES as i16 {
            cases.push(ship_case([0, frame, 1, 0, x, y], SHIP_PATHS[0], 0, 0));
        }
        for frame in 0..ANCHORED_FRAMES as i16 {
            for sound_played in [0, 1] {
                cases.push(ship_case(
                    [0x500, frame, 2, sound_played, x, y],
                    SHIP_PATHS[0],
                    0,
                    0,
                ));
            }
        }
    }
    for (number, drawn) in drawn_windows().into_iter().enumerate() {
        cases.push(DrawnCase {
            window: drawn.window,
            surface: drawn.surface,
            port_width: drawn.port_width,
            ..ship_case([0, 0, 3, 0, 0, 0], SHIP_PATHS[1], 0, 0x1234 * number as i32)
        });
        cases.push(DrawnCase {
            window: 0x56da_ebe3,
            port_width: drawn.port_width,
            ..ship_case([0, 0, 3, 1, 0, 0], SHIP_PATHS[1], 7, 0x7000_0000)
        });
    }
    for (deadline, ticks) in [
        (100, 99),
        (100, 100),
        (100, 101),
        (-5, 0x10_0000),
        (0x10_0000, -5),
    ] {
        cases.push(ship_case(
            [0, 0, 4, 0, 0, 0],
            SHIP_PATHS[0],
            deadline,
            ticks,
        ));
    }
    for state in [5, -1] {
        cases.push(ship_case([0, 0, state, 0, 0, 0], SHIP_PATHS[0], 0, 0));
    }
    cases
}

fn opening_with_ship(case: &DrawnCase) -> Opening {
    let [scroll, frame, state, sound_played, stopped_x, stopped_y] = case.numbers;
    let mut opening = Opening {
        window: Port {
            window: WindowRef(case.window),
            width: case.port_width,
            ..Port::default()
        },
        screen: Screen {
            window: WindowRef(case.window ^ CREDITS_SCREEN_BITS),
            ..Screen::default()
        },
        scene: Port {
            window: WindowRef(case.surface),
            ..Port::default()
        },
        behind_ship: Port {
            window: WindowRef(case.surface ^ BEHIND_SHIP_BITS),
            ..Port::default()
        },
        ship_path: case.more[..6]
            .chunks(2)
            .map(|place| Point {
                x: place[0],
                y: place[1],
            })
            .collect(),
        scroll,
        frame,
        state,
        sound_played: sound_played != 0,
        ship_stopped_at: Point {
            x: stopped_x,
            y: stopped_y,
        },
        title_deadline: joined_halves(case.more[6], case.more[7]),
        ..blank_opening()
    };
    shape_ship_frames(&mut opening.sailing_frames, SAILING_PICTURE);
    shape_ship_frames(&mut opening.stopping_frames, STOPPING_PICTURE);
    shape_ship_frames(&mut opening.anchored_frames, ANCHORED_PICTURE);
    number_pictures(std::slice::from_mut(&mut opening.logo), LOGO_PICTURE);
    opening
}

fn joined_halves(low: i16, high: i16) -> i32 {
    (low as u16 as u32 | (high as u16 as u32) << 16) as i32
}

fn ship_answer(game: &Game, opening: &Opening, tracks_played: i16) -> Vec<u8> {
    let mut bytes = game.random.state.to_le_bytes().to_vec();
    let sprite_number = opening.ship_sprite.map_or(-1, |sprite| sprite.bounds.left);
    let mut numbers = vec![
        tracks_played,
        opening.frame,
        opening.state,
        opening.ship_x,
        opening.ship_y,
        opening.ship_stopped_at.x,
        opening.ship_stopped_at.y,
        i16::from(opening.sound_played),
        i16::from(opening.sequence_done),
        sprite_number,
    ];
    for area in [opening.behind_ship_area, opening.ship_area] {
        numbers.extend([area.left, area.top, area.right, area.bottom]);
    }
    bytes.extend(numbers.into_iter().flat_map(i16::to_le_bytes));
    bytes.extend(opening.title_deadline.to_le_bytes());
    bytes
}

/// The game's random numbers start from the case's window, the clock gives the ticks the
/// case says, and the game's disc is in the drive with tunes played.
fn set_up_for_the_ship(case: &DrawnCase, game: &mut Game) -> ClockReporting {
    game.random.state = case.window;
    game.background_music_on = 1;
    game.event_music_on = 0;
    game.sound_effects_on = 0;
    game.is_game_disc_in_drive = true;
    game.is_other_disc_in_drive = false;
    ClockReporting {
        ticks: joined_halves(case.more[8], case.more[9]),
    }
}

/// The last track played and whether the game's disc is in the drive, and the ship's answer.
fn answer_with_the_ship(
    game: &Game,
    opening: &Opening,
    system: &mut NotingSystem,
) -> ([i16; 2], Vec<u8>) {
    let (tracks_played, last_track) = take_tracks_played(system);
    (
        [last_track, i16::from(game.is_game_disc_in_drive)],
        ship_answer(game, opening, tracks_played),
    )
}

#[test]
fn opening_do_ship_matches_the_original() {
    assert_drawn_with_more_as_the_original(
        "Opening_DoShip",
        &ship_cases(),
        |case, game, system| {
            let mut opening = opening_with_ship(case);
            let mut clock = set_up_for_the_ship(case, game);
            opening_do_ship(game, &mut opening, system, &mut clock);
            answer_with_the_ship(game, &opening, system)
        },
    );
}

#[test]
#[should_panic(expected = "Opening_DoShip reads place -1 of the 3 on the ship's path")]
fn opening_do_ship_refuses_a_place_before_the_path() {
    let case = ship_case([0, 0, 0, 0, 0, 0], SHIP_PATHS[0].map(|_| -1), 0, 0);
    let mut opening = opening_with_ship(&case);
    let mut game = case.game();
    let mut system = case.system();
    let mut clock = ClockReporting { ticks: 0 };
    opening_do_ship(&mut game, &mut opening, &mut system, &mut clock);
}

#[test]
#[should_panic(expected = "Opening_DoShip draws frame 18 of the ship's 18")]
fn opening_do_ship_refuses_a_frame_past_the_last() {
    let case = ship_case([0, 18, 1, 0, 0, 0], SHIP_PATHS[0], 0, 0);
    let mut opening = opening_with_ship(&case);
    let mut game = case.game();
    let mut system = case.system();
    let mut clock = ClockReporting { ticks: 0 };
    opening_do_ship(&mut game, &mut opening, &mut system, &mut clock);
}

/// Matches the runner of Opening_TimerProc in `oracle/groups/window_system.c`.
const SHIP_STOPPED_AT: Point = Point { x: 0x30, y: 0x50 };
/// Credits that start at scrolls the cases have and end a step of the pan later.
const TICK_CREDIT_CUES: [CreditCue; 5] = [
    CreditCue { start: 0, end: 2 },
    CreditCue {
        start: 0x10d,
        end: 0x10f,
    },
    CreditCue { start: 3, end: 5 },
    CreditCue {
        start: END_OF_CREDITS,
        end: 0x10,
    },
    CreditCue {
        start: 0x132,
        end: END_OF_CREDITS,
    },
];
const PAN_STEP: i16 = 2;

/// Mostly the credit that starts at the scroll or ends a step of the pan after it, where
/// there is one; otherwise any.
fn credit_due_at(dice: &mut Dice, scroll: i16) -> i16 {
    let due = TICK_CREDIT_CUES
        .iter()
        .position(|cue| cue.start == scroll || cue.end == scroll.wrapping_add(PAN_STEP));
    match due {
        Some(index) if !dice.one_in(4) => index as i16,
        _ => dice.roll(TICK_CREDIT_CUES.len() as u32) as i16,
    }
}

/// Every frame of each part of the ship's voyage as for Opening_DoShip, and the title
/// screen, its deadline and states past it; each with skips asked for and not, credits
/// counted to, shown and not, mostly one due at the scroll, and creatures as for
/// Opening_DoMonsters; and a tick with no opening.
///
/// Left out: frames and places on the ship's path past those there are, and credits past
/// those listed, which the routines refuse.
fn tick_cases() -> Vec<MonsterCase> {
    const SKIPS: [i16; 4] = [0, 1, 2, -1];
    const CREDITS_SHOWN: [i16; 4] = [0, 1, 2, -1];
    const DEADLINES: [(i32, i32); 3] = [(100, 99), (100, 101), (-5, 0x10_0000)];
    let mut voyages = Vec::new();
    for path in SHIP_PATHS {
        for scroll in [-1, 0, 1, 2, 3] {
            for frame in 0..SAILING_FRAMES as i16 {
                voyages.push((Some(scroll), frame, 0, path));
            }
        }
    }
    for (state, frames) in [(1, STOPPING_FRAMES), (2, ANCHORED_FRAMES)] {
        for frame in 0..frames as i16 {
            voyages.push((None, frame, state, SHIP_PATHS[0]));
        }
    }
    for state in [3, 4, 5, -1] {
        for _ in 0..DEADLINES.len() * SKIPS.len() {
            voyages.push((None, 0, state, SHIP_PATHS[1]));
        }
    }
    let mut dice = Dice(0x71c4);
    let mut cases = Vec::new();
    for (number, (scroll, frame, state, path)) in voyages.into_iter().enumerate() {
        let mut case = monster_case(&mut dice, number);
        let (deadline, ticks) = DEADLINES[number % DEADLINES.len()];
        let scroll = scroll.unwrap_or(case.drawn.numbers[0]);
        let drawn = ship_case(
            [
                scroll,
                frame,
                state,
                SKIPS[number / DEADLINES.len() % SKIPS.len()],
                credit_due_at(&mut dice, scroll),
                dice.pick(&CREDITS_SHOWN),
            ],
            path,
            deadline,
            ticks,
        );
        case.drawn = DrawnCase {
            inside: [1, 0, 0, 0],
            numbers: drawn.numbers,
            more: drawn.more,
            ..case.drawn
        };
        cases.push(case);
    }
    let no_opening = MonsterCase {
        drawn: DrawnCase {
            inside: [0; 4],
            ..cases[0].drawn
        },
        ..cases[0]
    };
    cases.push(no_opening);
    cases
}

fn opening_to_tick(case: &MonsterCase) -> Opening {
    let [_, _, _, skip, credit_index, credit_shown] = case.drawn.numbers;
    let mut opening = Opening {
        monster_events: case.events.to_vec(),
        monster_slots: case.slots,
        credit_cues: TICK_CREDIT_CUES.to_vec(),
        credit_index,
        credit_shown: credit_shown as i8,
        skip: skip as i8,
        sound_played: false,
        ship_stopped_at: SHIP_STOPPED_AT,
        ..opening_with_ship(&case.drawn)
    };
    number_monster_pictures(&mut opening);
    number_pictures(&mut opening.credit_banners, CREDIT_BANNER_PICTURE);
    opening
}

fn tick_answer(game: &Game, opening: &Opening, system: &mut NotingSystem) -> ([i16; 2], Vec<u8>) {
    let (numbers, ship) = answer_with_the_ship(game, opening, system);
    let mut answer: Vec<u8> = opening.monster_slots.iter().flat_map(slot_bytes).collect();
    answer.extend(ship);
    for number in [
        opening.scroll,
        i16::from(opening.skip),
        opening.credit_index,
        i16::from(opening.credit_shown),
    ] {
        answer.extend(number.to_le_bytes());
    }
    (numbers, answer)
}

#[test]
fn opening_timer_proc_matches_the_original() {
    assert_drawn_with_more_as_the_original(
        "Opening_TimerProc",
        &tick_cases(),
        |case, game, system| {
            let mut opening = opening_to_tick(case);
            let mut clock = set_up_for_the_ship(&case.drawn, game);
            let has_opening = case.drawn.inside[0] != 0;
            opening_timer_proc(
                game,
                has_opening.then_some(&mut opening),
                system,
                &mut clock,
            );
            tick_answer(game, &opening, system)
        },
    );
}

/// Map ports of the screen's size, of no size, below nought across, as large as 16 bits
/// hold and one pixel wide; on each of the windows, under main windows that differ; and the
/// window closed after one, two and three tasks.
#[test]
fn show_work_buffer_dialog_matches_the_original() {
    const SIZES: [(i16, i16); 5] = [(640, 480), (0, 0), (-1, 5), (0x7fff, 0x7fff), (1, 0x1e0)];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut variant = 0;
    for (width, height) in SIZES {
        for map_window in WINDOWS {
            for answer in [1u32, 2, 3] {
                variant += 1;
                let main_window = cycled(&WINDOWS, variant);
                oracle_input.extend(width.to_le_bytes());
                oracle_input.extend(height.to_le_bytes());
                oracle_input.extend(map_window.to_le_bytes());
                oracle_input.extend(main_window.to_le_bytes());
                oracle_input.extend(answer.to_le_bytes());

                let mut game = DrawnCase::PLAIN.game();
                game.main_window = Screen {
                    window: WindowRef(main_window),
                    ..Screen::default()
                };
                game.map_drawing.port = Port {
                    width,
                    height,
                    window: WindowRef(map_window),
                    ..Port::default()
                };
                let mut system = noting_system(answer);
                show_work_buffer_dialog(&mut game, &mut system, &Controls::default());
                ported_results.extend(i16::from(game.is_work_buffer_dismissed).to_le_bytes());
                extend_with_calls(&mut ported_results, &system);
            }
        }
    }
    assert_matches_original("show_work_buffer_dialog", &oracle_input, &ported_results);
}

/// Matches `oracle/groups/window_system.c`: the bytes of text a case of
/// ParseFancyTextAndShow gives.
const FANCY_TEXT_BYTES: usize = 64;
/// Where the game keeps its fonts, in the order the runner of ParseFancyTextAndShow numbers
/// them.
const FONTS_AT: [FarPointer; 9] = [
    TITLE_FONT_AT,
    REPORT_SMALL_FONT_AT,
    TINY_FONT_AT,
    INFO_SMALL_FONT_AT,
    INFO_LARGE_FONT_AT,
    NUMBER_FONT_AT,
    SMALL_FONT_AT,
    HEADING_FONT_AT,
    REPORT_FONT_AT,
];

struct FancyTextCase {
    drawn: DrawnCase,
    text: [u8; FANCY_TEXT_BYTES],
}

impl DrawnCaseWithMore for FancyTextCase {
    fn drawn(&self) -> &DrawnCase {
        &self.drawn
    }

    fn more_input(&self) -> Vec<u8> {
        self.text.to_vec()
    }
}

/// Plain words, words that wrap, broken lines with and without a space after the break,
/// colour marks in and around words, indents, a word wider than its area, no text, runs of
/// spaces and a space at the end; in areas narrow, wide, of no width and below nought;
/// written and not, in each font.
fn fancy_text_cases(through_draw_wrapped_text: bool) -> Vec<FancyTextCase> {
    const TEXTS: [&[u8]; 10] = [
        b"Hello world",
        b"The quick brown fox jumps over the lazy dog again",
        b"^Line one^ two^^three",
        b"Some {key} words} and {more}",
        b"\xf9Indented text with\xf9inner indents",
        b"averyveryverylongwordwithoutanyspaces then more",
        b"",
        b"two  spaces  ^ end ",
        b"a}b{c}d^}",
        b"trailing space ",
    ];
    const INSIDES: [[i16; 4]; 5] = [
        [0, 0, 40, 50],
        [10, 5, 130, 80],
        [0, 0, 600, 400],
        [5, 5, 5, 5],
        [20, 0, 0, 10],
    ];
    const DRAWN: [i16; 3] = [1, 0, 2];
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for text in TEXTS {
            for inside in INSIDES {
                let variant = cases.len();
                let font = (variant % FONTS_AT.len()) as i16;
                let mut text_bytes = [0; FANCY_TEXT_BYTES];
                text_bytes[..text.len()].copy_from_slice(text);
                cases.push(FancyTextCase {
                    drawn: DrawnCase {
                        inside,
                        numbers: [
                            font,
                            cycled(&DRAWN, variant),
                            i16::from(through_draw_wrapped_text),
                            0,
                            0,
                            0,
                        ],
                        text_length: cycled(&[0, 3], variant / 2),
                        ..window
                    },
                    text: text_bytes,
                });
            }
        }
    }
    cases
}

#[test]
fn parse_fancy_text_and_show_matches_the_original() {
    assert_drawn_with_more_as_the_original(
        "ParseFancyTextAndShow",
        &fancy_text_cases(false),
        |case, game, system| {
            let drawn = &case.drawn;
            let [font, should_draw, ..] = drawn.numbers;
            game.control_look.wrap_font = FONTS_AT[font as usize];
            let below = parse_fancy_text_and_show(
                game,
                system,
                &drawn.port(),
                &drawn.frame().rect,
                &case.text,
                should_draw != 0,
            );
            ([below, 0], Vec::new())
        },
    );
}

#[test]
fn draw_wrapped_text_matches_the_original() {
    assert_drawn_with_more_as_the_original(
        "draw_wrapped_text",
        &fancy_text_cases(true),
        |case, game, system| {
            let drawn = &case.drawn;
            game.control_look.wrap_font = FONTS_AT[drawn.numbers[0] as usize];
            draw_wrapped_text(game, system, &drawn.port(), &drawn.frame().rect, &case.text);
            (NO_NUMBERS, Vec::new())
        },
    );
}

#[test]
#[should_panic(expected = "ParseFancyTextAndShow needs 81 bytes for a line or word it keeps in 80")]
fn a_fancy_word_longer_than_its_room_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    game.control_look.wrap_font = SMALL_FONT_AT;
    parse_fancy_text_and_show(
        &game,
        &mut case.system(),
        &case.port(),
        &case.frame().rect,
        &[b'a'; 80],
        true,
    );
}

#[test]
#[should_panic(expected = "ParseFancyTextAndShow writes in the font at")]
fn fancy_text_in_no_font_is_refused() {
    let case = DrawnCase::PLAIN;
    parse_fancy_text_and_show(
        &case.game(),
        &mut case.system(),
        &case.port(),
        &case.frame().rect,
        b"text",
        true,
    );
}

/// Matches `oracle/groups/window_system.c` and `oracle/groups/text_lines.c`.
const FANCY_NAME_BYTES: usize = 16;
const SCRIPTED_TEXT_LINES: usize = 6;
const SCRIPTED_TEXT_BYTES: usize = 0x100;

/// A file of text DoFancyText reads: what the system answers each call on files, the
/// file's name, the tag looked for and the lines served with what the reader answers.
struct FancyFileCase {
    drawn: DrawnCase,
    file_answer: i32,
    name: &'static [u8],
    tag: &'static [u8],
    lines: ScriptedTextLines,
}

/// What the line reader answers for each line, and the line.
type ScriptedTextLines = [(i16, &'static [u8]); SCRIPTED_TEXT_LINES];

impl DrawnCaseWithMore for FancyFileCase {
    fn drawn(&self) -> &DrawnCase {
        &self.drawn
    }

    fn more_input(&self) -> Vec<u8> {
        let mut bytes = self.file_answer.to_le_bytes().to_vec();
        for text in [self.name, self.tag] {
            let mut field = text.to_vec();
            field.resize(FANCY_NAME_BYTES, 0);
            bytes.extend(field);
        }
        for (answer, text) in self.lines {
            let mut field = text.to_vec();
            field.resize(SCRIPTED_TEXT_BYTES, 0);
            bytes.extend(answer.to_le_bytes());
            bytes.extend(field);
        }
        bytes
    }
}

/// Files that open and not; the tag on the first line and on a later one, not there, only
/// part of a line's tag, followed by more, written without its mark, and on a line the
/// reader fails at; pages that end at an empty line, at a failed read and at the end of
/// the lines, with a tag line among them left out; readers that answer other than one; in
/// two fonts, in both windows.
#[test]
fn do_fancy_text_matches_the_original() {
    const NO_LINE: (i16, &[u8]) = (0, b"");
    const SCRIPTS: [(&[u8], ScriptedTextLines); 8] = [
        (
            b"COLONY",
            [
                (1, b"@COLONY"),
                (1, b"A colony is a {settlement} of colonists."),
                (1, b"It grows^as they come."),
                (1, b""),
                (1, b"Never read"),
                NO_LINE,
            ],
        ),
        (
            b"FORT",
            [
                (1, b"@COLONY"),
                (1, b"Not this page"),
                (1, b""),
                (1, b"@FORT"),
                (2, b"Walls\xf9and guns"),
                NO_LINE,
            ],
        ),
        (
            b"MISSING",
            [
                (1, b"@COLONY"),
                (1, b"A page"),
                (1, b""),
                (1, b"@FORT"),
                (1, b"Another"),
                NO_LINE,
            ],
        ),
        (
            b"FOR",
            [
                (1, b"@FORT"),
                (1, b"FOR"),
                (1, b"@FORTRESS"),
                (1, b"@FOR "),
                (1, b"@FO"),
                (1, b"Still not"),
            ],
        ),
        (
            b"DOCK",
            [
                (-1, b"@DOCK"),
                (1, b"Ships land here"),
                (1, b"@NOTE left out"),
                (1, b"and unload."),
                (0, b"read but failed"),
                (1, b"never read"),
            ],
        ),
        (
            b"LAST",
            [
                (1, b"x"),
                (1, b"y"),
                (1, b"z"),
                (1, b"w"),
                (1, b"@LAST"),
                (1, b"The page runs to the end"),
            ],
        ),
        (
            b"GONE",
            [
                (1, b"@OTHER"),
                (0, b"@GONE"),
                (1, b"unread"),
                (1, b""),
                NO_LINE,
                NO_LINE,
            ],
        ),
        (
            b"",
            [
                (1, b"@X"),
                (1, b"@"),
                (1, b"The empty tag's page"),
                (1, b""),
                NO_LINE,
                NO_LINE,
            ],
        ),
    ];
    const FONTS: [i16; 2] = [6, 8];
    const FILE_ANSWERS: [i32; 2] = [1, 0];

    let mut cases = Vec::new();
    for window in drawn_windows() {
        for font in FONTS {
            for file_answer in FILE_ANSWERS {
                for (tag, lines) in SCRIPTS {
                    cases.push(FancyFileCase {
                        drawn: DrawnCase {
                            numbers: [font, 0, 0, 0, 0, 0],
                            ..window
                        },
                        file_answer,
                        name: b"FANCY.TXT",
                        tag,
                        lines,
                    });
                }
            }
        }
    }
    assert_drawn_with_more_as_the_original("DoFancyText", &cases, |case, game, system| {
        let drawn = &case.drawn;
        game.control_look.wrap_font = FONTS_AT[drawn.numbers[0] as usize];
        system.files.answer = case.file_answer;
        let lines = case
            .lines
            .iter()
            .map(|(answer, text)| (*answer, text.to_vec()));
        system.files.text_lines = Some(TextLineScript {
            lines: lines.collect(),
            ..TextLineScript::default()
        });
        do_fancy_text(
            game,
            system,
            &drawn.port(),
            case.name,
            case.tag,
            &drawn.frame().rect,
        );
        let mut answer = Vec::new();
        system.files.extend_with_noted(&mut answer);
        let script = system.files.text_lines.as_ref().expect("the lines served");
        answer.extend(script.what_the_reader_was_given());
        (NO_NUMBERS, answer)
    });
}

/// The names of the texts the runner of draw_text_resource serves, which end with their
/// zero byte as the game's own texts do within their resources.
const FANCY_TEXT_NAMES: [&[u8]; 3] = [b"FANCY", b"PEDIA_LONG", b"EMPTY"];

/// Each served text, in areas narrow, wide and of no width, in each font.
#[test]
fn draw_text_resource_matches_the_original() {
    const INSIDES: [[i16; 4]; 3] = [[0, 0, 40, 50], [10, 5, 300, 80], [5, 5, 5, 5]];
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for text in 0..FANCY_TEXT_NAMES.len() as i16 {
            for inside in INSIDES {
                let font = (cases.len() % FONTS_AT.len()) as i16;
                cases.push(DrawnCase {
                    inside,
                    numbers: [font, text, 0, 0, 0, 0],
                    ..window
                });
            }
        }
    }
    assert_drawn_as_the_original("draw_text_resource", &cases, |case, game, system| {
        let [font, text, ..] = case.numbers;
        game.control_look.wrap_font = FONTS_AT[font as usize];
        draw_text_resource(
            game,
            system,
            &case.port(),
            FANCY_TEXT_NAMES[text as usize],
            &case.frame().rect,
        );
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "draw_text_resource reads a text past the 34 bytes of its resource")]
fn a_text_resource_with_no_end_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    game.control_look.wrap_font = SMALL_FONT_AT;
    draw_text_resource(
        &game,
        &mut case.system(),
        &case.port(),
        b"INDEPENDENT",
        &case.frame().rect,
    );
}

#[test]
#[should_panic(expected = "draw_text_resource would copy a name of 32 letters into 32 bytes")]
fn a_text_resource_name_too_long_is_refused() {
    let case = DrawnCase::PLAIN;
    draw_text_resource(
        &case.game(),
        &mut case.system(),
        &case.port(),
        &[b'N'; 32],
        &case.frame().rect,
    );
}

/// Matches the runner of PediaWin_DoFathersArticle: the fathers' group of entries.
const FATHERS_GROUP: i16 = 5;

/// Lists of none, one and three fathers' entries from the first father, the eighth and the
/// twenty-third; each entry chosen, none and one past the last.
///
/// Left out: fathers whose article the runner does not serve, for which the oracle's
/// stand-in serves its first text where the system finds none.
#[test]
fn pedia_win_do_fathers_article_matches_the_original() {
    const ENTRY_COUNTS: [i16; 3] = [0, 1, 3];
    const CHOSEN: [i16; 5] = [-1, 0, 1, 2, 5];
    const FIRST_FATHERS: [i16; 3] = [0, 7, 22];
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for entry_count in ENTRY_COUNTS {
            for chosen in CHOSEN {
                for first_father in FIRST_FATHERS {
                    cases.push(DrawnCase {
                        numbers: [entry_count, chosen, first_father, 0, 0, 0],
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_as_the_original("PediaWin_DoFathersArticle", &cases, |case, game, system| {
        let [entry_count, chosen, first_father, ..] = case.numbers;
        name_the_fathers(game);
        let mut entries = PediaEntries::new();
        for entry in 0..entry_count {
            pedia_win_add_string(&mut entries, 0, FATHERS_GROUP, first_father + entry);
        }
        entries.chosen = chosen;
        pedia_win_do_fathers_article(game, system, &case.port(), &case.frame(), &mut entries);
        NO_NUMBERS
    });
}

/// Father f is named by stored text f % STORED_TEXTS, as the runner names them.
fn name_the_fathers(game: &mut Game) {
    for (father, number) in game.fathers.iter_mut().zip(0i16..) {
        write_i16(&mut father.0, fathers::NAME_OFFSET, number % STORED_TEXTS);
    }
}

#[test]
#[should_panic(expected = "PediaWin_DoFathersArticle reads byte 150 of a table that holds 150")]
fn an_article_past_the_fathers_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    let mut entries = PediaEntries::new();
    pedia_win_add_string(&mut entries, 0, FATHERS_GROUP, FATHER_COUNT as i16);
    entries.chosen = 0;
    pedia_win_do_fathers_article(
        &mut game,
        &mut case.system(),
        &case.port(),
        &case.frame(),
        &mut entries,
    );
}

/// Matches the runner of PediaWin_DoCargoArticle: the cargo group of entries, and the
/// stored texts that say "fish" and "with".
const CARGO_GROUP: i16 = 0;
const CARGO_FISH_AND_WITH: [i16; 2] = [60, 61];

/// One entry of each kind of line the article tells apart: food, horses, silver, ore,
/// tools, raw goods, made goods, trade goods and goods past the sixteen with a name of
/// their own; and lists of none, one and two entries, each chosen, none and one past the
/// last.
///
/// Left out: goods whose article the runner does not serve, for which the oracle's
/// stand-in serves its first text where the system finds none.
#[test]
fn pedia_win_do_cargo_article_matches_the_original() {
    const ALONE: [i16; 9] = [0, 2, 6, 7, 8, 11, 13, 14, 19];
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for goods in ALONE {
            cases.push(DrawnCase {
                numbers: [1, 0, goods, 0, 0, 0],
                ..window
            });
        }
        for entry_count in [0, 1, 2] {
            for chosen in [-1, 0, 1, 3] {
                cases.push(DrawnCase {
                    numbers: [entry_count, chosen, 6, 0, 0, 0],
                    ..window
                });
            }
        }
    }
    assert_drawn_as_the_original("PediaWin_DoCargoArticle", &cases, |case, game, system| {
        let [entry_count, chosen, first_goods, ..] = case.numbers;
        *game = game_with_named_goods(case);
        [game.misc_words[MISC_FISH], game.misc_words[MISC_WITH]] = CARGO_FISH_AND_WITH;
        let mut entries = PediaEntries::new();
        for entry in 0..entry_count {
            pedia_win_add_string(&mut entries, 0, CARGO_GROUP, first_goods + entry);
        }
        entries.chosen = chosen;
        pedia_win_do_cargo_article(game, system, &case.port(), &case.frame(), &mut entries);
        NO_NUMBERS
    });
}

#[test]
#[should_panic(
    expected = "PediaWin_DoCargoArticle is asked for goods 20 of the 20 that have names"
)]
fn an_article_about_goods_without_a_name_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    let mut entries = PediaEntries::new();
    pedia_win_add_string(&mut entries, 0, CARGO_GROUP, 20);
    entries.chosen = 0;
    pedia_win_do_cargo_article(
        &mut game,
        &mut case.system(),
        &case.port(),
        &case.frame(),
        &mut entries,
    );
}

/// Matches the runner of PediaWin_DoJobArticle: the jobs' group of entries, the stored
/// texts that name the buildings, and the jobs that can be worked in a building.
const JOB_GROUP: i16 = 3;
const BUILDING_NAMES_FROM: i16 = 40;
const JOBS_IN_BUILDINGS: usize = 19;
const JOB_FISH_WORD: i16 = 60;

fn job_building_width(resource: i16) -> i16 {
    12 + resource % 5
}

fn job_building_height(resource: i16) -> i16 {
    resource % 6 * 5 - 3
}

/// Every job the article tells apart: one that makes goods, the fisherman, the
/// tobacconist, the carpenter, the preacher and the statesman, the last that makes
/// something, the first that makes nothing, the convert; each done in no building, in a
/// line of three, two and one buildings, with buildings below nought of two kinds ending
/// a line; pictures whose height is odd and below nought; names so wide below nought that
/// what the job makes is placed at nought and below it; and lists of none and two
/// entries, each chosen, none and one past the last.
///
/// Left out: jobs whose article the runner does not serve, for which the oracle's
/// stand-in serves its first text where the system finds none.
#[test]
fn pedia_win_do_job_article_matches_the_original() {
    const JOBS: [i16; 11] = [0, 3, 8, 10, 13, 16, 17, 18, 19, 26, 27];
    const FIRST_BUILDINGS: [i16; 6] = [-1, 0, 3, 4, 5, 20];
    // Names this wide place what the job makes at nought, and below it, after the first of
    // buildings 3, 4 and 5, whose pictures are 16, 12 and 13 wide.
    const TEXT_LENGTHS_PLACING_WHAT_IS_MADE: [i16; 2] = [-68, -100];
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for job in JOBS {
            for first_building in FIRST_BUILDINGS {
                for last_built_into in [-1, -5] {
                    cases.push(DrawnCase {
                        numbers: [1, 0, job, first_building, last_built_into, 0],
                        ..window
                    });
                }
            }
        }
        for entry_count in [0, 2] {
            for chosen in [-1, 0, 1, 2] {
                cases.push(DrawnCase {
                    numbers: [entry_count, chosen, 16, 0, -1, 0],
                    ..window
                });
            }
        }
        for text_length in TEXT_LENGTHS_PLACING_WHAT_IS_MADE {
            cases.push(DrawnCase {
                numbers: [1, 0, 0, 3, -1, 0],
                text_length,
                letter_width: 0,
                ..window
            });
        }
    }
    assert_drawn_as_the_original("PediaWin_DoJobArticle", &cases, |case, game, system| {
        let [entry_count, chosen, first_job, first_building, last_built_into, _] = case.numbers;
        name_the_jobs_and_buildings(game, case, system);
        game.misc_words[MISC_FISH] = JOB_FISH_WORD;
        for (building, number) in game.buildings.iter_mut().zip(0i16..) {
            let built_into = if number % 3 == 2 {
                last_built_into
            } else {
                number + 1
            };
            building.0[GREATER_BUILDING_OFFSET] = built_into as u8;
        }
        game.building_of_job[..JOBS_IN_BUILDINGS].fill(first_building as u8);
        for (picture, number) in game.icon_sprites.iter_mut().zip(0i16..) {
            picture.area.bottom = 8 + number % 5;
        }
        let mut entries = PediaEntries::new();
        for entry in 0..entry_count {
            pedia_win_add_string(&mut entries, 0, JOB_GROUP, first_job + entry);
        }
        entries.chosen = chosen;
        pedia_win_do_job_article(game, system, &case.port(), &case.frame(), &mut entries);
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "PediaWin_DoJobArticle reads byte 224 of a table that holds 224")]
fn an_article_past_the_jobs_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    let mut entries = PediaEntries::new();
    pedia_win_add_string(&mut entries, 0, JOB_GROUP, game.specialties.len() as i16);
    entries.chosen = 0;
    pedia_win_do_job_article(
        &mut game,
        &mut case.system(),
        &case.port(),
        &case.frame(),
        &mut entries,
    );
}

/// Matches the runner of PediaWin_DoBuildingsArticle: the buildings' group of entries, and
/// the stored text that says "prerequisite".
const BUILDING_GROUP: i16 = 4;
const MISC_PREREQUISITE: usize = 188;
const MISC_PREREQUISITE_WORD: i16 = 55;

/// Names the jobs' experts, the goods and the buildings, and sizes the buildings'
/// pictures, as the runners of the job and buildings articles do.
fn name_the_jobs_and_buildings(game: &mut Game, case: &DrawnCase, system: &mut NotingSystem) {
    *game = game_with_named_goods(case);
    let specialty_count = game.specialties.len() as i16;
    for (specialty, number) in game.specialties.iter_mut().zip(0i16..) {
        write_i16(&mut specialty.0, SPECIALTY_NAME_OFFSET, number);
        write_i16(
            &mut specialty.0,
            SPECIALTY_EXPERT_NAME_OFFSET,
            specialty_count + number,
        );
    }
    for (building, number) in game.buildings.iter_mut().zip(0i16..) {
        write_i16(
            &mut building.0,
            BUILDING_NAME_OFFSET,
            (BUILDING_NAMES_FROM + number) % STORED_TEXTS,
        );
    }
    system.picture_widths = Some(job_building_width);
    system.picture_heights = Some(job_building_height);
}

/// Buildings without a picture, with a picture whose height is odd and below nought, with
/// the larger text and with neither; worked by no job, by each job whose goods or picture
/// the article tells apart, and by the two jobs it does not show; built up from no building,
/// from below nought of another kind, from the first building and from another; and lists
/// of none and two entries, each chosen, none and one past the last. The font texts are
/// wrapped in is compared after.
///
/// Left out: buildings whose article the runner does not serve, for which the oracle's
/// stand-in serves its first text where the system finds none.
#[test]
fn pedia_win_do_buildings_article_matches_the_original() {
    const BUILDINGS: [i16; 10] = [0, 3, 5, 12, 13, 14, 15, 16, 31, 41];
    const JOBS: [i16; 9] = [-1, -3, 0, 8, 13, 16, 17, 18, 21];
    const LESSER_BUILDINGS: [i16; 4] = [-1, -2, 0, 30];
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for building in BUILDINGS {
            for job in JOBS {
                for lesser in LESSER_BUILDINGS {
                    cases.push(DrawnCase {
                        numbers: [1, 0, building, job, lesser, 0],
                        ..window
                    });
                }
            }
        }
        for entry_count in [0, 2] {
            for chosen in [-1, 0, 1, 2] {
                cases.push(DrawnCase {
                    numbers: [entry_count, chosen, 12, 9, 2, 0],
                    ..window
                });
            }
        }
    }
    assert_drawn_as_the_original(
        "PediaWin_DoBuildingsArticle",
        &cases,
        |case, game, system| {
            let [entry_count, chosen, first_building, job, lesser, _] = case.numbers;
            name_the_jobs_and_buildings(game, case, system);
            for building in &mut game.buildings {
                building.0[LESSER_BUILDING_OFFSET] = lesser as u8;
            }
            game.job_of_building.fill(job as u8);
            game.misc_words[MISC_PREREQUISITE] = MISC_PREREQUISITE_WORD;
            game.control_look.wrap_font = FONTS_AT[0];
            let mut entries = PediaEntries::new();
            for entry in 0..entry_count {
                pedia_win_add_string(&mut entries, 0, BUILDING_GROUP, first_building + entry);
            }
            entries.chosen = chosen;
            pedia_win_do_buildings_article(game, system, &case.port(), &case.frame(), &mut entries);
            let wrap_font = FONTS_AT
                .iter()
                .position(|font| *font == game.control_look.wrap_font)
                .map_or(-1, |place| place as i16);
            [wrap_font, 0]
        },
    );
}

#[test]
#[should_panic(expected = "PediaWin_DoBuildingsArticle reads byte 504 of a table that holds 504")]
fn an_article_past_the_buildings_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    let mut entries = PediaEntries::new();
    pedia_win_add_string(&mut entries, 0, BUILDING_GROUP, 42);
    entries.chosen = 0;
    pedia_win_do_buildings_article(
        &mut game,
        &mut case.system(),
        &case.port(),
        &case.frame(),
        &mut entries,
    );
}

/// Matches the runner of PediaWin_DoTerrainArticle: the terrains' group of entries, the
/// stored texts that name the resources and the forest, and the numbers that mark the
/// grounds and the other terrain pictures.
const TERRAIN_GROUP: i16 = 2;
const TERRAIN_JOBS: usize = 9;
const RESOURCE_NAMES_FROM: i16 = 30;
const FOREST_WORD: i16 = 50;
const FEATURE_FOREST_WORD: usize = 0;
const GROUNDS_MARKED_FROM: i16 = 0x300;
const TERRAIN_PICTURES_MARKED_FROM: i16 = 0x400;

/// Sets up a case of PediaWin_DoTerrainArticle as its runner does.
fn set_up_the_terrains(game: &mut Game, yielding_jobs: i16, bonus: i16) {
    for (specialty, number) in game.specialties.iter_mut().zip(0i16..) {
        write_i16(&mut specialty.0, SPECIALTY_NAME_OFFSET, number);
    }
    number_the_misc_words(game);
    for (facts, number) in game.terrain_facts.iter_mut().zip(0i16..) {
        facts.0 = [0; TERRAIN_FACTS_RECORD_BYTES];
        write_i16(&mut facts.0, TERRAIN_NAME_OFFSET, number);
        facts.0[TERRAIN_MOVEMENT_OFFSET] = (number + 1) as u8;
        facts.0[TERRAIN_DEFENCE_OFFSET] = (number % 4) as u8;
        for job in 0..TERRAIN_JOBS {
            if yielding_jobs >> job & 1 != 0 {
                facts.0[TERRAIN_YIELDS_OFFSET + job] = job as u8 + 2;
            }
        }
        game.terrain_bonuses[number as usize] = bonus;
    }
    for (name, number) in game.resource_names.iter_mut().zip(0i16..) {
        *name = RESOURCE_NAMES_FROM + number;
    }
    game.feature_words[FEATURE_FOREST_WORD] = FOREST_WORD;
    for (ground, number) in game.map_art.bases.iter_mut().zip(0i16..) {
        *ground = Sprite::EMPTY;
        ground.bounds.left = GROUNDS_MARKED_FROM + number;
    }
    for (picture, number) in game.map_art.terrain.iter_mut().zip(0i16..) {
        *picture = Sprite::EMPTY;
        picture.bounds.left = TERRAIN_PICTURES_MARKED_FROM + number;
    }
    for (square, number) in game.forest_pattern.iter_mut().zip(0u8..) {
        *square = number * 5 % 16;
    }
}

/// Every terrain that is drawn or named apart: a plain kind and the kind whose forest is
/// a ground, each with a forest named so and not, ice, ocean, sea lane, mountains and
/// hills; each yielding to no job and to three, with no bonus resource and with one. Then
/// the first terrain with each set of jobs whose yields or notes differ and each bonus
/// resource the yields tell apart, one below nought besides the one that means none; and
/// lists of none and two entries, each chosen, none and one past the last. Ports of a
/// height that puts the article above the frame's top, and below it.
///
/// Left out: terrains whose article the runner does not serve, for which the oracle's
/// stand-in serves its first text where the system finds none; and more jobs with yields
/// at once, whose calls would be more than are compared.
#[test]
fn pedia_win_do_terrain_article_matches_the_original() {
    const TERRAINS: [i16; 14] = [0, 1, 3, 8, 9, 15, 16, 17, 23, 24, 25, 26, 27, 28];
    const YIELDING_JOBS: [i16; 5] = [0, 0x111, 0x0c6, 0x020, 0x008];
    const BONUSES: [i16; 11] = [-1, -2, 3, 4, 5, 6, 7, 9, 10, 12, 13];
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for (terrain, port_height) in TERRAINS.into_iter().zip([10, 300].into_iter().cycle()) {
            for yielding_jobs in [0, 0x111] {
                for bonus in [-1, 9] {
                    cases.push(DrawnCase {
                        numbers: [1, 0, terrain, yielding_jobs, bonus, port_height],
                        ..window
                    });
                }
            }
        }
        for yielding_jobs in YIELDING_JOBS {
            for bonus in BONUSES {
                cases.push(DrawnCase {
                    numbers: [1, 0, 0, yielding_jobs, bonus, 200],
                    ..window
                });
            }
        }
        for entry_count in [0, 2] {
            for chosen in [-1, 0, 1, 2] {
                cases.push(DrawnCase {
                    numbers: [entry_count, chosen, 27, 0x111, 9, 200],
                    ..window
                });
            }
        }
    }
    assert_drawn_as_the_original("PediaWin_DoTerrainArticle", &cases, |case, game, system| {
        let [entry_count, chosen, first_terrain, yielding_jobs, bonus, port_height] = case.numbers;
        set_up_the_terrains(game, yielding_jobs, bonus);
        let port = Port {
            height: port_height,
            ..case.port()
        };
        let mut entries = PediaEntries::new();
        for entry in 0..entry_count {
            pedia_win_add_string(&mut entries, 0, TERRAIN_GROUP, first_terrain + entry);
        }
        entries.chosen = chosen;
        pedia_win_do_terrain_article(game, system, &port, &case.frame(), &mut entries);
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "PediaWin_DoTerrainArticle reads byte 464 of a table that holds 464")]
fn an_article_past_the_terrains_is_refused() {
    let case = DrawnCase::PLAIN;
    let mut game = case.game();
    let mut entries = PediaEntries::new();
    pedia_win_add_string(&mut entries, 0, TERRAIN_GROUP, 29);
    entries.chosen = 0;
    pedia_win_do_terrain_article(
        &mut game,
        &mut case.system(),
        &case.port(),
        &case.frame(),
        &mut entries,
    );
}

/// Matches the runner of PopupBoxDraw in `oracle/groups/window_system.c`: what each slot
/// of a window's table of handlers holds.
const BORDERED_SLOT_EMPTY: u8 = 0;
const BORDERED_SLOT_CLICK: u8 = 1;
const BORDERED_SLOT_KEY: u8 = 2;
const BORDERED_SLOT_OTHER: u8 = 3;

fn bordered_slot(handler: Handler) -> u8 {
    match handler {
        Handler::NONE => BORDERED_SLOT_EMPTY,
        BORDERED_WIN_DISMISS_1020_667C => BORDERED_SLOT_CLICK,
        BORDERED_WIN_DISMISS_1020_665A => BORDERED_SLOT_KEY,
        _ => BORDERED_SLOT_OTHER,
    }
}

/// The one caller's window, windows of no size, narrower than the margins, just wide and
/// tall enough for one tile, below nought, and wider than tall and taller than wide, each
/// at three places, made by each answer of the system inside each main window.
///
/// Left out: windows whose tiles take more calls than the oracle notes, and windows within
/// a step of the 16-bit limits, whose tiling never ends (B88).
#[test]
fn popup_box_draw_matches_the_original() {
    const SIZES: [(i16, i16); 8] = [
        (400, 240),
        (0, 0),
        (5, 6),
        (7, 7),
        (65, 50),
        (-5, -9),
        (300, 100),
        (70, 400),
    ];
    const PLACES: [(i16, i16); 3] = [(0, 0), (10, 20), (-3, 7)];
    const PALETTES: [u16; 3] = [0, 0x0b21, 0xffff];
    const UNTOUCHED_BYTE: u8 = 0x5a;
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut variant = 0;
    for (width, height) in SIZES {
        for (x, y) in PLACES {
            for window_made in ANSWERS {
                variant += 1;
                let main_window = cycled(&WINDOWS, variant);
                let palette = cycled(&PALETTES, variant);
                for number in [x, y, width, height] {
                    oracle_input.extend(number.to_le_bytes());
                }
                oracle_input.extend(window_made.to_le_bytes());
                oracle_input.extend(main_window.to_le_bytes());
                oracle_input.extend(palette.to_le_bytes());

                let mut game = Game::blank();
                game.game_palette = colors_of_palette(palette);
                game.is_bordered_window_dismissed = true;
                game.main_window = Screen {
                    window: WindowRef(main_window),
                    ..Screen::default()
                };
                let mut background_tile = [Sprite::EMPTY];
                number_pictures(&mut background_tile, BACKGROUND_TILE_PICTURE);
                game.background_tile = background_tile[0];
                let mut window = game_window_of_all_bytes(UNTOUCHED_BYTE);
                window.port.window = GAME_WINDOW_SURFACE;
                let mut system = noting_system(window_made);
                popup_box_draw(
                    &mut game,
                    &mut system,
                    &mut window,
                    INITIALISED_SCREEN_AT,
                    x,
                    y,
                    width,
                    height,
                );
                ported_results.extend(i16::from(game.is_bordered_window_dismissed).to_le_bytes());
                ported_results.extend(window.table.handlers.map(bordered_slot));
                assert!(system.calls.len() <= NOTED_CALLS);
                extend_with_calls(&mut ported_results, &system);
            }
        }
    }
    assert_matches_original("PopupBoxDraw", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "PopupBoxDraw tiles up to 32763, and a step from 32762 wraps for ever")]
fn a_bordered_window_too_tall_to_tile_is_refused() {
    let mut window = game_window_of_all_bytes(0);
    popup_box_draw(
        &mut Game::blank(),
        &mut noting_system(0),
        &mut window,
        INITIALISED_SCREEN_AT,
        0,
        0,
        10,
        i16::MAX - 1,
    );
}

/// Matches the runner of map_draw_tile_rect in `oracle/groups/window_system.c`.
const TILE_WIPE_MAP_PIXELS: u32 = 0x1070_3100;
const TILE_WIPE_MAP_ROWS: u32 = 0x1070_3200;
const TILE_WIPE_WINDOW_PIXELS: u32 = 0x1070_3300;
const TILE_WIPE_WINDOW_ROWS: u32 = 0x1070_3400;

/// Blocks of squares at, after and before the first square shown, of no columns and no
/// rows, at the zooms from squares of no size to squares twelve dots across, on two
/// windows, from two random states.
///
/// Left out: blocks fewer than no columns or rows wide, which wipe_rows refuses; and larger
/// squares, whose rows of dots take more calls than the oracle notes.
#[test]
fn map_draw_tile_rect_matches_the_original() {
    const BLOCKS: [[i16; 6]; 6] = [
        [0, 0, 1, 1, 0, 0],
        [5, 9, 2, 1, 2, 3],
        [2, 3, 0, 1, 5, 9],
        [7, 7, 1, 0, 7, 7],
        [10, 2, 3, 1, 8, 2],
        [1, 1, 4, 2, 1, 0],
    ];
    const RANDOM_STATES: [u32; 2] = [0, 0x56da_ebe3];
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for numbers in BLOCKS {
            for zoom in -8..=-5 {
                for random in RANDOM_STATES {
                    let mut more = [0; 10];
                    more[0] = zoom;
                    more[1] = random as i16;
                    more[2] = (random >> 16) as i16;
                    cases.push(DrawnCase {
                        numbers,
                        more,
                        ..window
                    });
                }
            }
        }
    }
    assert_drawn_with_more_as_the_original("map_draw_tile_rect", &cases, |case, game, system| {
        let [column, row, columns, rows, first_column, first_row] = case.numbers;
        game.view.first_column = first_column;
        game.view.first_row = first_row;
        game.map_drawing.port = Port {
            window: WindowRef(case.surface ^ PICTURE_SURFACE_MARK),
            pixels: FarPointer(TILE_WIPE_MAP_PIXELS),
            rows: FarPointer(TILE_WIPE_MAP_ROWS),
            ..Port::default()
        };
        game.random.state = joined_halves(case.more[1], case.more[2]) as u32;
        let window = GameWindowParts {
            port: Port {
                pixels: FarPointer(TILE_WIPE_WINDOW_PIXELS),
                rows: FarPointer(TILE_WIPE_WINDOW_ROWS),
                ..case.port()
            },
            screen: case.screen(),
            table: EventTable::EMPTY,
            events: EventWindow::default(),
            dialog: DialogWindow::default(),
            game: GameWindow::default(),
        };
        let map_window = MapWindow {
            zoom: case.more[0],
            ..MapWindow::default()
        };
        map_draw_tile_rect(
            game,
            system,
            &window,
            &case.frame(),
            &map_window,
            column,
            row,
            columns,
            rows,
        );
        (NO_NUMBERS, game.random.state.to_le_bytes().to_vec())
    });
}

/// Stretches of the calls from the first dot, across each change of block down a column and
/// across, through the middle, and to the last dot and the showing of the port, on two
/// windows, with the port's bounds the screen's. Between them they set every colour's block.
#[test]
fn draw_palette_chart_matches_the_original() {
    const DOTS: i32 = 0x100 * 0x100;
    let stretches = [
        0,
        0xf0,
        0x1000 - 0x50,
        0x2000 + 0xe0,
        DOTS / 2 - 0x50,
        DOTS - 0x80,
    ];
    let mut first_dots: Vec<i32> = stretches.to_vec();
    first_dots.extend((0..0x100).map(|column| column * 0x100 + 0x80));
    let mut cases = Vec::new();
    for (number, first) in first_dots.into_iter().enumerate() {
        let mut more = [0; 10];
        more[0] = first as i16;
        more[1] = (first >> 16) as i16;
        cases.push(DrawnCase {
            more,
            ..drawn_windows()[number % 2]
        });
    }
    assert_drawn_with_more_as_the_original("draw_palette_chart", &cases, |case, _, system| {
        let port = Port {
            bounds: Rect {
                left: 0,
                top: 0,
                right: 640,
                bottom: 480,
            },
            ..case.port()
        };
        draw_palette_chart(system, &port, &case.screen());
        let first = joined_halves(case.more[0], case.more[1]) as usize;
        system.calls.drain(..first.min(system.calls.len()));
        system.calls.truncate(NOTED_CALLS);
        (NO_NUMBERS, Vec::new())
    });
}

/// Every combination of the marks, and marks past them, for the first, a middle and the
/// last icon, at places at, after and before the frame's corner, at every zoom the player
/// can choose and the smallest, on two windows with two colours drawn with.
///
/// Left out: icons past the game's, which draw_marker refuses.
fn marker_cases() -> Vec<DrawnCase> {
    const PLACES: [(i16, i16); 3] = [(0, 0), (0x30, 0x58), (-5, -1)];
    const ZOOMS: [i16; 10] = [-8, -4, -3, -2, -1, 0, 1, 2, 3, 4];
    let last_icon = ICON_SPRITE_COUNT as i16 - 1;
    let mut cases = Vec::new();
    for window in drawn_windows() {
        for picture in [0, 0x41, last_icon] {
            for marks in (0..0x10).chain([0x10, -1]) {
                for (x, y) in PLACES {
                    let zoom = cycled(&ZOOMS, cases.len());
                    cases.push(DrawnCase {
                        numbers: [picture, x, y, marks, zoom, 0],
                        ..window
                    });
                }
            }
        }
    }
    cases
}

#[test]
fn draw_marker_matches_the_original() {
    assert_drawn_as_the_original("draw_marker", &marker_cases(), |case, game, system| {
        let [picture, x, y, marks, zoom, _] = case.numbers;
        let map_window = MapWindow {
            zoom,
            ..MapWindow::default()
        };
        draw_marker(
            game,
            system,
            &case.port(),
            &case.frame(),
            &map_window,
            picture,
            x,
            y,
            marks,
        );
        NO_NUMBERS
    });
}

#[test]
fn map_draw_marker_matches_the_original() {
    assert_drawn_as_the_original("map_draw_marker", &marker_cases(), |case, game, system| {
        let [picture, x, y, marks, zoom, _] = case.numbers;
        game.map_window = MapWindowObject {
            port: case.port(),
            child: case.frame(),
            map: MapWindow {
                zoom,
                ..MapWindow::default()
            },
            ..MapWindowObject::default()
        };
        map_draw_marker(game, system, picture, x, y, marks);
        NO_NUMBERS
    });
}

#[test]
#[should_panic(expected = "draw_marker draws icon 132 of the 132 the game has")]
fn draw_marker_refuses_an_icon_past_the_games() {
    let case = DrawnCase::PLAIN;
    draw_marker(
        &case.game(),
        &mut case.system(),
        &case.port(),
        &case.frame(),
        &MapWindow::default(),
        ICON_SPRITE_COUNT as i16,
        0,
        0,
        WITH_THE_PICTURE,
    );
}

/// Matches the oracle's runner of the dialogs that set a game up: the handlers it names, in
/// the order of the numbers it notes them by, from one.
const CHOICE_HANDLERS: [Handler; 6] = [
    SET_NATIONS_LEFT_MOUSE_CLICK,
    SET_NATIONS_OK_BUTTON_CLICK,
    SET_DIFFICULTY_LEFT_MOUSE_CLICK,
    SET_DIFFICULTY_OK_BUTTON_CLICK,
    CUSTOMIZE_LEFT_MOUSE_CLICK,
    CUSTOMIZE_OK_BUTTON_CLICK,
];
const CHOICE_HANDLER_NONE: i16 = 0;
const CHOICE_HANDLER_OTHER: i16 = -1;
/// Where the dialog's part is that the original makes the window whose event is handled.
const CHOICE_DIALOG_PART: WindowRef = WindowRef(INITIALISED_SCREEN_AT.0 + 0x26);

fn choice_handler_number(handler: Handler) -> i16 {
    if handler == Handler::NONE {
        return CHOICE_HANDLER_NONE;
    }
    CHOICE_HANDLERS
        .iter()
        .position(|named| *named == handler)
        .map_or(CHOICE_HANDLER_OTHER, |place| place as i16 + 1)
}

/// Matches the oracle's runner: the size of a game window object, and of a button.
const GAME_WINDOW_BYTES: u32 = 0xc4;
const BUTTON_BYTES: u32 = 0x22;
const RECT_BYTES: u32 = 8;

/// Where the oracle's dialog keeps its two buttons, after its boxes and `kept_numbers`
/// numbers.
fn choice_dialog_places(box_count: u32, kept_numbers: u32) -> DialogPlaces {
    let accept =
        INITIALISED_SCREEN_AT.0 + GAME_WINDOW_BYTES + box_count * RECT_BYTES + kept_numbers * 2;
    DialogPlaces {
        object: INITIALISED_SCREEN_AT,
        accept_control: FarPointer(accept),
        cancel_control: FarPointer(accept + BUTTON_BYTES),
    }
}

const CHOICE_CONTROL_NONE: i16 = 0;
const CHOICE_CONTROL_ACCEPT: i16 = 1;
const CHOICE_CONTROL_CANCEL: i16 = 2;
const CHOICE_CONTROL_OTHER: i16 = 3;

fn choice_control_number(control: FarPointer, places: &DialogPlaces) -> i16 {
    match control {
        FarPointer(0) => CHOICE_CONTROL_NONE,
        _ if control == places.accept_control => CHOICE_CONTROL_ACCEPT,
        _ if control == places.cancel_control => CHOICE_CONTROL_CANCEL,
        _ => CHOICE_CONTROL_OTHER,
    }
}

/// A case of the dialogs that set a game up, as `oracle/groups/window_system.c` reads it.
struct ChoiceDialogCase {
    has_backdrop: bool,
    main_window: u32,
    backdrop_window: u32,
    options: [i16; 4],
    button: i16,
    port_size: (i16, i16),
    answer: u32,
}

impl ChoiceDialogCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = self.choice_bytes();
        let (width, height) = self.port_size;
        for number in [width, height] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.extend(self.answer.to_le_bytes());
        bytes
    }

    /// The part of the case that the runners of the dialogs and of their callers share.
    fn choice_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![u8::from(self.has_backdrop)];
        bytes.extend(self.main_window.to_le_bytes());
        bytes.extend(self.backdrop_window.to_le_bytes());
        for number in self.options.into_iter().chain([self.button]) {
            bytes.extend(number.to_le_bytes());
        }
        bytes
    }

    fn game(&self) -> Game {
        let mut game = DrawnCase::PLAIN.game();
        give_the_powers_their_texts(&mut game);
        give_the_levels_their_texts(&mut game);
        game.world_options = self.options;
        game.main_window = Screen {
            window: WindowRef(self.main_window),
            ..Screen::default()
        };
        if self.has_backdrop {
            game.backdrop_window = BACKDROP_OBJECT;
            game.backdrop = Some(EventWindowParts {
                screen: Screen {
                    window: WindowRef(self.backdrop_window),
                    ..Screen::default()
                },
                table: EventTable::EMPTY,
                events: EventWindow::NOT_RUNNING,
            });
        }
        game
    }

    fn system(&self) -> NotingSystem {
        let mut system = DrawnCase::PLAIN.system();
        system.answer = self.answer;
        system.pair = (640, 480);
        system.clicked_button = self.button;
        system.focus_object = Some(INITIALISED_SCREEN_AT);
        system
    }
}

const UNTOUCHED_BYTE: u8 = 0x5a;

/// The dialog's window parts and its buttons' controls, made by its class over bytes that
/// were all `UNTOUCHED_BYTE`, its drawing port given its surface.
fn made_choice_window(
    case: &ChoiceDialogCase,
    make: MakeChoiceWindow,
    places: &DialogPlaces,
) -> (ChoiceWindowParts, Controls) {
    let mut accept_control = filled_control(UNTOUCHED_BYTE);
    let mut cancel_control = filled_control(UNTOUCHED_BYTE);
    let mut window = ChoiceWindowParts {
        window: game_window_of_all_bytes(UNTOUCHED_BYTE),
        accept_button: filled_button(UNTOUCHED_BYTE),
        cancel_button: filled_button(UNTOUCHED_BYTE),
        picture: filled_port(UNTOUCHED_BYTE),
    };
    make(&mut window, &mut accept_control, &mut cancel_control);
    window.window.port.window = GAME_WINDOW_SURFACE;
    (window.window.port.width, window.window.port.height) = case.port_size;
    let mut controls = Controls::default();
    controls.keep_at(places.accept_control, accept_control);
    controls.keep_at(places.cancel_control, cancel_control);
    (window, controls)
}

/// The answer after the numbers the dialog keeps, as the oracle writes it.
fn choice_dialog_answer(
    window: &ChoiceWindowParts,
    controls: &Controls,
    places: &DialogPlaces,
    system: &NotingSystem,
) -> Vec<u8> {
    let mut answer = Vec::new();
    for (address, button) in [
        (places.accept_control, &window.accept_button),
        (places.cancel_control, &window.cancel_button),
    ] {
        let control = controls.get(address).expect("the dialog keeps its buttons");
        let mut numbers = vec![control.kind, control.id];
        numbers.extend([
            control.area.left,
            control.area.top,
            control.area.right,
            control.area.bottom,
        ]);
        numbers.extend([
            control.system_window,
            i16::from(control.initial_focus),
            i16::from(control.hotkey),
            control.hotkey_position,
            i16::from(control.window == CHOICE_DIALOG_PART),
            choice_control_number(control.next, places),
            button.enabled,
        ]);
        for number in numbers {
            answer.extend(number.to_le_bytes());
        }
    }
    let first = choice_control_number(window.window.dialog.first_control, places);
    answer.extend(first.to_le_bytes());
    extend_with_calls(&mut answer, system);
    answer
}

fn numbers_bytes(numbers: &[i16]) -> Vec<u8> {
    numbers
        .iter()
        .flat_map(|number| number.to_le_bytes())
        .collect()
}

type ChoiceOfOneInit<const BOXES: usize> = fn(
    &mut Game,
    &mut NotingSystem,
    &mut Controls,
    &mut ChoiceOfOneDialog<BOXES>,
    &DialogPlaces,
) -> i16;

fn choice_of_one_answer<const BOXES: usize>(
    case: &ChoiceDialogCase,
    make: MakeChoiceWindow,
    init: ChoiceOfOneInit<BOXES>,
) -> Vec<u8> {
    const KEPT_NUMBERS: u32 = 2;
    let places = choice_dialog_places(BOXES as u32, KEPT_NUMBERS);
    let mut game = case.game();
    let mut system = case.system();
    let (window, mut controls) = made_choice_window(case, make, &places);
    let untouched_number = i16::from_le_bytes([UNTOUCHED_BYTE; 2]);
    let mut dialog = ChoiceOfOneDialog {
        window,
        boxes: [Rect {
            left: untouched_number,
            top: untouched_number,
            right: untouched_number,
            bottom: untouched_number,
        }; BOXES],
        choice: ChoiceOfOne {
            last_over: untouched_number,
            chosen: untouched_number,
        },
        ending: ChoiceDialog {
            done: untouched_number,
            cancelled: untouched_number,
        },
    };
    let given = init(&mut game, &mut system, &mut controls, &mut dialog, &places);
    let mut answer = numbers_bytes(&[given]);
    answer.extend(numbers_bytes(&game.world_options));
    answer.extend(dialog.boxes.iter().flat_map(area_bytes));
    answer.extend(numbers_bytes(&[
        dialog.choice.last_over,
        dialog.choice.chosen,
    ]));
    answer.extend(numbers_bytes(&[
        dialog.ending.done,
        dialog.ending.cancelled,
    ]));
    answer.extend(choice_dialog_answer(
        &dialog.window,
        &controls,
        &places,
        &system,
    ));
    answer
}

fn customize_answer(case: &ChoiceDialogCase) -> Vec<u8> {
    const KEPT_NUMBERS: u32 = 8;
    let places = choice_dialog_places(CUSTOMIZE_BOX_COUNT as u32, KEPT_NUMBERS);
    let mut game = case.game();
    let mut system = case.system();
    let (window, mut controls) = made_choice_window(case, customize_ctor, &places);
    let untouched_number = i16::from_le_bytes([UNTOUCHED_BYTE; 2]);
    let mut dialog = CustomizeDialog {
        window,
        boxes: [Rect {
            left: untouched_number,
            top: untouched_number,
            right: untouched_number,
            bottom: untouched_number,
        }; CUSTOMIZE_BOX_COUNT],
        state: CustomizeState {
            last_over: [untouched_number; 4],
            chosen_boxes: [untouched_number; 4],
            chosen_family: untouched_number,
        },
        ending: ChoiceDialog {
            done: untouched_number,
            cancelled: untouched_number,
        },
    };
    let given = customize_init(&mut game, &mut system, &mut controls, &mut dialog, &places);
    let mut answer = numbers_bytes(&[given]);
    answer.extend(numbers_bytes(&game.world_options));
    answer.extend(dialog.boxes.iter().flat_map(area_bytes));
    answer.extend(numbers_bytes(&dialog.state.last_over));
    answer.extend(numbers_bytes(&dialog.state.chosen_boxes));
    answer.extend(numbers_bytes(&[
        dialog.ending.done,
        dialog.ending.cancelled,
        dialog.state.chosen_family,
    ]));
    answer.extend(choice_dialog_answer(
        &dialog.window,
        &controls,
        &places,
        &system,
    ));
    answer
}

/// Over the main window and over a backdrop; the accept button, the cancel button and a
/// button of another number clicked, after one, two and three tasks; the options of the
/// New World each at nought, one and two; the dialog's drawing port as large as the screen,
/// and smaller and larger, short enough that its buttons rise above its top.
///
/// Left out: options outside nought to two, which the game never holds, and whose boxes
/// Customize_DrawIt refuses to outline.
fn choice_dialog_cases() -> Vec<ChoiceDialogCase> {
    const OPTIONS: [[i16; 4]; 5] = [
        [0, 0, 0, 0],
        [1, 2, 0, 1],
        [2, 2, 2, 2],
        [2, 1, 0, 2],
        [0, 1, 2, 0],
    ];
    const PORT_SIZES: [(i16, i16); 5] =
        [(640, 480), (300, 20), (1000, 700), (3, 29), (30000, 30000)];
    let mut cases = Vec::new();
    let mut variant = 0;
    for has_backdrop in [false, true] {
        for button in [0x64, 0x65, 0x66] {
            for options in OPTIONS {
                variant += 1;
                cases.push(ChoiceDialogCase {
                    has_backdrop,
                    main_window: cycled(&WINDOWS, variant),
                    backdrop_window: cycled(&WINDOWS, variant + 1),
                    options,
                    button,
                    port_size: cycled(&PORT_SIZES, variant),
                    answer: cycled(&[1, 2, 3], variant),
                });
            }
        }
    }
    cases
}

fn assert_choice_dialog_matches(
    routine: &str,
    ported_answer: impl Fn(&ChoiceDialogCase) -> Vec<u8>,
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in choice_dialog_cases() {
        oracle_input.extend(case.oracle_input());
        ported_results.extend(ported_answer(&case));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn set_nations_init_matches_the_original() {
    assert_choice_dialog_matches("SetNations_Init", |case| {
        choice_of_one_answer(case, set_nations_ctor, set_nations_init)
    });
}

#[test]
fn set_difficulty_init_matches_the_original() {
    assert_choice_dialog_matches("SetDifficulty_Init", |case| {
        choice_of_one_answer(case, set_difficulty_ctor, set_difficulty_init)
    });
}

#[test]
fn customize_init_matches_the_original() {
    assert_choice_dialog_matches("Customize_Init", customize_answer);
}

type ShowChoiceDialog = fn(&mut Game, &mut NotingSystem, &mut Controls) -> i16;

/// A case of the routines that show the dialogs that set a game up, as
/// `oracle/groups/window_system.c` reads it: a dialog's case whose port size goes unread,
/// and the player's nation and the level of difficulty before.
struct ChoiceWrapperCase {
    choice: ChoiceDialogCase,
    nation: i16,
    difficulty: u8,
}

impl ChoiceWrapperCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = self.choice.choice_bytes();
        bytes.extend(self.nation.to_le_bytes());
        bytes.push(self.difficulty);
        bytes.extend(self.choice.answer.to_le_bytes());
        bytes
    }

    fn ported_answer(&self, show: ShowChoiceDialog) -> Vec<u8> {
        let mut game = self.choice.game();
        game.header.set_player_nation(self.nation);
        game.header.set_difficulty(self.difficulty);
        let mut system = self.choice.system();
        system.focus_object = Some(WindowRef::ON_THE_STACK);
        let given = show(&mut game, &mut system, &mut Controls::default());
        let mut answer = numbers_bytes(&[
            given,
            game.header.player_nation(),
            i16::from(game.header.difficulty()),
        ]);
        answer.extend(numbers_bytes(&game.world_options));
        extend_with_calls(&mut answer, &system);
        answer
    }
}

/// The cases of the dialogs, each with a nation and a level of difficulty before that no
/// choice gives back.
fn assert_choice_wrapper_matches(routine: &str, show: ShowChoiceDialog) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (variant, choice) in choice_dialog_cases().into_iter().enumerate() {
        let case = ChoiceWrapperCase {
            choice,
            nation: 7 + variant as i16,
            difficulty: 9 + variant as u8,
        };
        oracle_input.extend(case.oracle_input());
        ported_results.extend(case.ported_answer(show));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn set_nation_matches_the_original() {
    assert_choice_wrapper_matches("set_nation", set_nation);
}

#[test]
fn set_difficulty_matches_the_original() {
    assert_choice_wrapper_matches("set_difficulty", set_difficulty);
}

#[test]
fn customize_matches_the_original() {
    assert_choice_wrapper_matches("customize", customize);
}

/// Matches `oracle/groups/window_system.c`.
const SIZED_PICTURE_SLOTS: usize = 3;
const TEXT_OF_A_PICTURE: &[u8] = b"pic";

/// A picture a sized popup is given: the game's icon it shows, whether it has a text, and
/// the icon's width and height.
#[derive(Clone, Copy)]
struct SizedPicture {
    icon: i16,
    has_text: bool,
    width: i16,
    height: i16,
}

/// A case of `Popup_compute_size`, as `oracle/groups/window_system.c` reads it.
struct ComputeSizeCase {
    script: Script,
    width: i16,
    columns: i16,
    list_height: i16,
    row_height: i16,
    padding_down: i16,
    padding_across: i16,
    gap_down: i16,
    gap_across: i16,
    least_height: i16,
    asked: (i16, i16),
    origin: (i16, i16),
    figure: i16,
    tribe: i16,
    nation: i16,
    player_nation: i16,
    anger: i16,
    desktop: Rect,
    pictures: Vec<SizedPicture>,
}

fn frame_picture_width(resource: i16) -> i16 {
    0x20 + resource % 0x41
}

fn frame_picture_height(resource: i16) -> i16 {
    resource.wrapping_mul(37) % 0x180
}

impl ComputeSizeCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        extend_with_script(&mut bytes, &self.script);
        let desktop = self.desktop;
        let mut numbers = vec![
            self.width,
            self.columns,
            self.list_height,
            self.row_height,
            self.padding_down,
            self.padding_across,
            self.gap_down,
            self.gap_across,
            self.least_height,
            self.asked.0,
            self.asked.1,
            self.origin.0,
            self.origin.1,
            self.figure,
            self.tribe,
            self.nation,
            self.player_nation,
            self.anger,
            desktop.left,
            desktop.top,
            desktop.right,
            desktop.bottom,
            self.pictures.len() as i16,
        ];
        for slot in 0..SIZED_PICTURE_SLOTS {
            let picture = self.pictures.get(slot).copied().unwrap_or(SizedPicture {
                icon: 0,
                has_text: false,
                width: 0,
                height: 0,
            });
            numbers.extend([
                picture.icon,
                i16::from(picture.has_text),
                picture.width,
                picture.height,
            ]);
        }
        bytes.extend(numbers_bytes(&numbers));
        bytes
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        for picture in &self.pictures {
            let area = Rect {
                left: 0,
                top: 0,
                right: picture.width,
                bottom: picture.height,
            };
            let sprite = &mut game.icon_sprites[picture.icon as usize];
            *sprite = Sprite::EMPTY;
            sprite.bounds = area;
            sprite.area = area;
        }
        game.popup_figure = self.figure;
        game.popup_tribe = self.tribe;
        game.popup_nation = self.nation;
        game.header.set_player_nation(self.player_nation);
        let tribe = usize::try_from(self.tribe).ok().filter(|&tribe| tribe < 8);
        let nation = usize::try_from(self.player_nation)
            .ok()
            .filter(|&nation| nation < 4);
        if let (Some(tribe), Some(nation)) = (tribe, nation) {
            let anger_at = TRIBE_ANGER_OFFSET + nation * 2;
            game.tribes[tribe].0[anger_at..anger_at + 2].copy_from_slice(&self.anger.to_le_bytes());
        }
        game
    }

    fn popup(&self, system: &mut NotingSystem) -> Popup {
        let font = Font {
            handle: 0,
            height: 0,
        };
        let mut popup = scripted_popup(&self.script);
        for &step in &self.script.steps {
            run_step(system, &mut popup, &font, step);
        }
        for (place, picture) in self.pictures.iter().enumerate() {
            let sprite_at = FarPointer(ICON_SPRITES_AT.0 + picture.icon as u32 * 0x20);
            let text = picture.has_text.then_some(TEXT_OF_A_PICTURE);
            popup_sprite(system, &mut popup, sprite_at, place as i16, text);
        }
        popup.width = self.width;
        popup.columns = self.columns;
        popup.list_height = self.list_height;
        popup.row_height = self.row_height;
        popup.vertical_padding = self.padding_down;
        popup.horizontal_padding = self.padding_across;
        popup.vertical_gap = self.gap_down;
        popup.horizontal_gap = self.gap_across;
        popup.min_height = self.least_height;
        (popup.requested_left, popup.requested_top) = self.asked;
        (popup.origin_left, popup.origin_top) = self.origin;
        popup.poured_lines = PouredLines([STALE_POURED_LINE; POURED_LINE_SLOTS]);
        popup
    }

    fn ported_answer(&self) -> Vec<u8> {
        let game = self.game();
        let mut system = NotingSystem {
            desktop: self.desktop,
            picture_widths: Some(frame_picture_width),
            picture_heights: Some(frame_picture_height),
            ..script_system(&self.script)
        };
        let mut popup = self.popup(&mut system);
        system.calls.clear();
        let given = popup_compute_size(&game, &mut system, &mut popup);
        let mut bytes = numbers_bytes(&[
            given,
            popup.edit_count,
            popup.position_left,
            popup.position_top,
            popup.box_width,
            popup.box_height,
            popup.text_left,
            popup.text_top,
            popup.item_left,
            popup.item_top,
            popup.edit_left,
            popup.edit_top,
            popup.picture_left,
            popup.picture_top,
            popup.width,
            popup.item_width,
            popup.edit_width,
            popup.picture_row_wraps,
            popup.picture_row_height,
            popup.button_count,
            popup.button_width,
            popup.button_top,
            popup.window_left,
            popup.window_top,
            popup.window_width,
            popup.window_height,
            popup.box_left,
            popup.box_top,
            popup.framed,
        ]);
        for slot in popup.buttons {
            bytes.extend(numbers_bytes(&[slot.command, slot.x]));
        }
        bytes.extend(held_place_bytes(popup.first_edit));
        bytes.extend(held_place_bytes(popup.poured_lines.0[0].text));
        for sprite in [popup.portrait, popup.tile] {
            let bounds = sprite.bounds;
            bytes.extend(numbers_bytes(&[
                bounds.left,
                bounds.top,
                bounds.right,
                bounds.bottom,
            ]));
        }
        extend_with_calls(&mut bytes, &system);
        bytes
    }
}

/// Matches the tribes' records: where a tribe's anger with each nation is.
const TRIBE_ANGER_OFFSET: usize = 70;

/// Short words, so that every line is laid out to an end at the widths the cases give.
const SIZED_LINES: [&[u8]; 4] = [b"to be", b"a b c", b"word", b"go on"];
const SIZED_ITEMS: [&[u8]; 3] = [b"one", b"two", b"three"];

fn random_sized_steps(dice: &mut Dice) -> Vec<Step> {
    let mut steps = Vec::new();
    for _ in 0..dice.roll(3) {
        steps.push(Step::AddLine(dice.pick(&SIZED_LINES)));
    }
    match dice.roll(4) {
        0 => {}
        1 => {
            for id in 0..1 + dice.roll(3) as i16 {
                steps.push(Step::AddItem(dice.pick(&SIZED_ITEMS), id));
            }
        }
        2 => {
            for limit in 1..2 + dice.roll(2) as i16 {
                steps.push(Step::AddEdit {
                    label: b"name",
                    text: None,
                    letter_limit: limit * 3,
                });
            }
        }
        _ => {
            steps.push(Step::AddItem(b"one", 1));
            steps.push(Step::AddEdit {
                label: b"name",
                text: None,
                letter_limit: 4,
            });
        }
    }
    for _ in 0..dice.roll(3) {
        steps.push(Step::AddButton(dice.pick(&[
            b"~Yes" as &[u8],
            b"~No",
            b"More",
        ])));
    }
    steps.truncate(SCRIPT_STEPS);
    steps
}

/// A frame: none, a figure, the King, a tribe or a nation, each of every kind there is.
fn random_frame(dice: &mut Dice) -> (i16, i16, i16) {
    const NONE: i16 = -1;
    match dice.roll(5) {
        0 => (NONE, NONE, NONE),
        1 => (dice.roll(6) as i16, NONE, NONE),
        2 => (NONE, 8, NONE),
        3 => (NONE, dice.roll(8) as i16, dice.pick(&[NONE, 2])),
        _ => (NONE, NONE, dice.roll(4) as i16),
    }
}

fn random_compute_size_case(dice: &mut Dice) -> ComputeSizeCase {
    let steps = random_sized_steps(dice);
    let (figure, tribe, nation) = random_frame(dice);
    let pictures = (0..dice.roll(SIZED_PICTURE_SLOTS as u32 + 1))
        .map(|_| SizedPicture {
            icon: dice.roll(0x84) as i16,
            has_text: dice.one_in(3),
            width: dice.pick(&[0, 8, 20, 32, 40]),
            height: dice.pick(&[0, 10, 20, 32, 50]),
        })
        .collect();
    ComputeSizeCase {
        script: Script {
            answer: dice.pick(&[0, 1, 4, 9]),
            letter_width: dice.pick(&[0, 1, 2, 3]),
            flags: dice.pick(&[0, 1, 0x40, 0x41, 0x1000, 0x1041, 4, 0x45]),
            item_width: dice.pick(&[0, 30, 90]),
            edit_width: dice.pick(&[0, 50, 120]),
            arena_avail: 0x400,
            ..Script::of(&steps)
        },
        width: dice.pick(&[60, 80, 100, 150, 300]),
        columns: dice.pick(&[-1, 0, 1, 2, 3]),
        list_height: dice.pick(&[0, 40, 90]),
        row_height: dice.pick(&[0, 9, 14]),
        padding_down: dice.pick(&[0, 2, 5]),
        padding_across: dice.pick(&[0, 2, 7]),
        gap_down: dice.pick(&[0, 5, 9]),
        gap_across: dice.pick(&[0, 4, 11]),
        least_height: dice.pick(&[0, 30, 50, 300]),
        asked: (dice.pick(&[-1, 0, 33]), dice.pick(&[-1, 0, 44])),
        origin: (dice.pick(&[0, 7, -3]), dice.pick(&[0, 9, -2])),
        figure,
        tribe,
        nation,
        player_nation: dice.roll(4) as i16,
        anger: dice.pick(&[0, 24, 25, 49, 50, 74, 75, 100]),
        desktop: dice.pick(&DESKTOPS),
        pictures,
    }
}

/// Each nation's frame around popups of every least height up to 300, so that the frame's
/// height meets its portrait's.
fn nation_frame_height_sweep(dice: &mut Dice) -> Vec<ComputeSizeCase> {
    let mut cases = Vec::new();
    for nation in 0..4 {
        for least_height in 0..=300 {
            cases.push(ComputeSizeCase {
                figure: -1,
                tribe: -1,
                nation,
                least_height,
                ..random_compute_size_case(dice)
            });
        }
    }
    cases
}

#[test]
fn popup_compute_size_matches_the_original() {
    let mut dice = Dice(0x5153);
    let mut cases: Vec<ComputeSizeCase> = (0..4000)
        .map(|_| random_compute_size_case(&mut dice))
        .collect();
    cases.extend(nation_frame_height_sweep(&mut dice));
    let oracle_input: Vec<u8> = cases
        .iter()
        .flat_map(ComputeSizeCase::oracle_input)
        .collect();
    let ported_results: Vec<u8> = cases
        .iter()
        .flat_map(ComputeSizeCase::ported_answer)
        .collect();
    assert_matches_original("Popup_compute_size", &oracle_input, &ported_results);
}

/// A case of `Popup_make_window`, as `oracle/groups/window_system.c` reads it.
struct MakeWindowCase {
    script: Script,
    has_window: bool,
    over_the_backdrop: bool,
    owner_window: WindowRef,
    place: (i16, i16, i16, i16),
    desktop: Rect,
}

impl MakeWindowCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        extend_with_script(&mut bytes, &self.script);
        bytes.extend(numbers_bytes(&[
            i16::from(self.has_window),
            i16::from(self.over_the_backdrop),
        ]));
        bytes.extend(self.owner_window.0.to_le_bytes());
        let (left, top, width, height) = self.place;
        let desktop = self.desktop;
        bytes.extend(numbers_bytes(&[
            left,
            top,
            width,
            height,
            desktop.left,
            desktop.top,
            desktop.right,
            desktop.bottom,
        ]));
        bytes
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        let owner = Screen {
            window: self.owner_window,
            ..Screen::default()
        };
        if self.over_the_backdrop {
            game.backdrop_window = popup_backdrop::BACKDROP_OBJECT;
            game.backdrop = Some(EventWindowParts {
                screen: owner,
                table: EventTable::EMPTY,
                events: EventWindow::NOT_RUNNING,
            });
            game.popup_parent = popup_backdrop::BACKDROP_OBJECT;
        } else {
            game.main_window = owner;
            game.popup_parent = MAIN_WINDOW_OBJECT;
        }
        game
    }

    fn ported_answer(&self) -> Vec<u8> {
        let game = self.game();
        let mut system = NotingSystem {
            desktop: self.desktop,
            ..script_system(&self.script)
        };
        let font = Font {
            handle: 0,
            height: 0,
        };
        let mut popup = scripted_popup(&self.script);
        for &step in &self.script.steps {
            run_step(&mut system, &mut popup, &font, step);
        }
        if self.has_window {
            popup.window_object = Some(POPUP_WINDOW_OBJECT);
        }
        (
            popup.window_left,
            popup.window_top,
            popup.window_width,
            popup.window_height,
        ) = self.place;
        system.calls.clear();
        let given = popup_make_window(&game, &mut system, &mut popup);
        let is_made = given == WINDOW_MADE;
        let window = &popup.window;
        let mut bytes = numbers_bytes(&[
            given,
            i16::from(popup.window_object.is_some()),
            i16::from(is_made && window.table.handlers[Event::KeyDownAfter as usize] == KEY_CLICK),
            i16::from(is_made && window.game.relayout == PORT_UPDATE),
        ]);
        let system_window = if is_made {
            window.screen.window
        } else {
            WindowRef::NONE
        };
        bytes.extend(system_window.0.to_le_bytes());
        extend_with_calls(&mut bytes, &system);
        bytes
    }
}

/// A desktop as wide as the game's screen and one row taller.
const ONE_ROW_TALLER_DESKTOP: Rect = Rect {
    left: 0,
    top: 0,
    right: 0x280,
    bottom: 481,
};

#[test]
fn popup_make_window_matches_the_original() {
    let mut dice = Dice(0x3364);
    let titles: [Option<&'static [u8]>; 3] = [None, Some(b"Title"), Some(b"")];
    let mut cases = Vec::new();
    for title in titles {
        for has_window in [false, true] {
            for over_the_backdrop in [false, true] {
                for desktop in DESKTOPS.into_iter().chain([ONE_ROW_TALLER_DESKTOP]) {
                    let steps: Vec<Step> = title.map(Step::SetTitle).into_iter().collect();
                    cases.push(MakeWindowCase {
                        script: Script {
                            answer: dice.pick(&[0x0d0d_0101, 0x0d0d_0102]),
                            ..Script::of(&steps)
                        },
                        has_window,
                        over_the_backdrop,
                        owner_window: WindowRef(dice.pick(&[0x0e0e_0001, 0x0e0e_0002])),
                        place: (
                            dice.pick(&[0, 17, -5]),
                            dice.pick(&[0, 23, -9]),
                            dice.pick(&[1, 200, 640]),
                            dice.pick(&[1, 150, 480]),
                        ),
                        desktop,
                    });
                }
            }
        }
    }
    let oracle_input: Vec<u8> = cases
        .iter()
        .flat_map(MakeWindowCase::oracle_input)
        .collect();
    let ported_results: Vec<u8> = cases
        .iter()
        .flat_map(MakeWindowCase::ported_answer)
        .collect();
    assert_matches_original("Popup_make_window", &oracle_input, &ported_results);
}

/// Matches `oracle/groups/window_system.c`: the system window of the main window the
/// popups of `Popup_make_controls`'s cases open over, and the fonts before they are made.
const MADE_CONTROLS_OWNER: WindowRef = WindowRef(0x0e0e_0001);
const FONT_BEFORE_MAKING: FarPointer = FarPointer(0x5a5a_5a5a);
const CHAIN_LIMIT: usize = 24;
const MADE_PART_NUMBERS: usize = 6;
const ITEM_TEXT_BYTES: usize = 16;
const NAMED_LIST_BOX: i16 = 0x100;
const NAMED_CHECK_BOX: i16 = 0x200;
const NAMED_RADIO_SET: i16 = 0x300;
const NAMED_REGION: i16 = 0x400;
const NAMED_EDIT_BOX: i16 = 0x500;
const NAMED_BUTTON: i16 = 0x600;
const NAMED_ELSEWHERE: i16 = 0x7fff;
const POPUP_DIALOG_PART: WindowRef = WindowRef(POPUP_WINDOW_OBJECT.0 + 0x26);

fn handler_name(handler: Handler) -> i16 {
    match handler {
        Handler::NONE => 0,
        RADIO_DOUBLE_CLICK => 1,
        SPRITE_CLICK => 2,
        BUTTON_CLICK => 3,
        _ => 9,
    }
}

fn named_among<T>(made: &Option<MadeControls<T>>, address: FarPointer, name: i16) -> Option<i16> {
    let made = made.as_ref()?;
    (0..made.parts.len())
        .find(|&index| made.address_of(index) == address)
        .map(|index| name + index as i16)
}

/// The name `oracle/groups/window_system.c` gives the control at `address`.
fn popup_control_name(popup: &Popup, address: FarPointer) -> i16 {
    if address == FarPointer::NONE {
        return 0;
    }
    if popup
        .list_box
        .is_some_and(|list_box| list_box.address == address)
    {
        return NAMED_LIST_BOX;
    }
    if popup.radios.is_some_and(|radios| radios.address == address) {
        return NAMED_RADIO_SET;
    }
    named_among(&popup.check_boxes, address, NAMED_CHECK_BOX)
        .or_else(|| named_among(&popup.regions, address, NAMED_REGION))
        .or_else(|| named_among(&popup.edit_boxes, address, NAMED_EDIT_BOX))
        .or_else(|| named_among(&popup.button_controls, address, NAMED_BUTTON))
        .unwrap_or(NAMED_ELSEWHERE)
}

fn made_part<T: Copy>(made: &Option<MadeControls<T>>, index: usize) -> T {
    made.as_ref().unwrap().parts[index]
}

fn made_part_numbers(popup: &Popup, name: i16) -> [i16; MADE_PART_NUMBERS] {
    let index = (name & 0xff) as usize;
    let mut numbers = [0; MADE_PART_NUMBERS];
    match name & !0xff {
        NAMED_LIST_BOX => numbers[0] = popup.list_box.unwrap().part.count,
        NAMED_CHECK_BOX => {
            let check_box: CheckBox = made_part(&popup.check_boxes, index);
            numbers[..3].copy_from_slice(&[
                handler_name(check_box.on_change),
                check_box.checked,
                check_box.enabled,
            ]);
        }
        NAMED_RADIO_SET => {
            let radios = popup.radios.unwrap().part;
            numbers = [
                handler_name(radios.on_change),
                handler_name(radios.on_double_click),
                handler_name(radios.on_right_button_down),
                radios.count,
                radios.columns,
                radios.current_item,
            ];
        }
        NAMED_REGION => {
            let region: Region = made_part(&popup.regions, index);
            numbers[..5].copy_from_slice(&[
                handler_name(region.on_enter),
                handler_name(region.on_leave),
                handler_name(region.on_click),
                handler_name(region.on_press),
                handler_name(region.on_double_click),
            ]);
        }
        NAMED_EDIT_BOX => {
            let edit_box: EditBox = made_part(&popup.edit_boxes, index);
            numbers[..3].copy_from_slice(&[
                handler_name(edit_box.on_change),
                handler_name(edit_box.key_filter),
                i16::from(edit_box.multiline),
            ]);
        }
        NAMED_BUTTON => {
            let button: Button = made_part(&popup.button_controls, index);
            numbers[..3].copy_from_slice(&[
                button.enabled,
                handler_name(button.action),
                button.color,
            ]);
        }
        _ => {}
    }
    numbers
}

/// The popup and its controls as `write_made_controls` writes them.
fn made_controls_answer(game: &Game, controls: &Controls, popup: &Popup) -> Vec<u8> {
    let look = &game.control_look;
    let is_the_popups = |font: FarPointer| i16::from(font == popup.font_at);
    let mut bytes = numbers_bytes(&[
        popup.flags,
        popup.item_count,
        i16::from(game.popup_is_current),
        is_the_popups(look.control_font),
        is_the_popups(look.button_font),
        is_the_popups(look.editbox_font),
        is_the_popups(look.default_font),
    ]);
    let dialog = &popup.window.dialog;
    let mut address = dialog.first_control;
    for _ in 0..CHAIN_LIMIT {
        let name = popup_control_name(popup, address);
        let control = controls.get(address).copied();
        let numbers = control.map_or([0; 12], |control| {
            [
                name,
                control.kind,
                i16::from(control.window == POPUP_DIALOG_PART),
                control.area.left,
                control.area.top,
                control.area.right,
                control.area.bottom,
                control.system_window,
                i16::from(control.initial_focus),
                i16::from(control.hotkey),
                control.hotkey_position,
                control.id,
            ]
        });
        let [name, kind, in_dialog, left, top, right, bottom, handle, focus, key, key_at, id] =
            numbers;
        bytes.extend(numbers_bytes(&[
            name, kind, id, in_dialog, left, top, right, bottom, handle, focus, key, key_at,
        ]));
        bytes.extend(numbers_bytes(&made_part_numbers(popup, name)));
        address = control.map_or(FarPointer::NONE, |control| control.next);
    }
    bytes.extend(numbers_bytes(&[
        popup_control_name(popup, dialog.ok_button),
        popup_control_name(popup, dialog.cancel_button),
        i16::from(dialog.keyboard_nav),
    ]));
    let mut item = popup.first_item;
    for _ in 0..SCRIPT_STEPS {
        let mut text = [0; ITEM_TEXT_BYTES];
        if let Some(place) = item {
            let memory = popup.arena.memory.as_deref().unwrap();
            let text_at = place_held_at(memory, place + ITEM_TEXT).unwrap();
            let letters = memory[text_at..]
                .iter()
                .take(ITEM_TEXT_BYTES)
                .take_while(|&&letter| letter != 0);
            for (slot, &letter) in text.iter_mut().zip(letters) {
                *slot = letter;
            }
            item = place_held_at(memory, place + ITEM_NEXT);
        }
        bytes.extend(text);
    }
    bytes
}

/// A case of `Popup_make_controls`: a popup sized as for `Popup_compute_size`, with as many
/// more items after its pictures as it says, then given its window over the main window and
/// its controls.
struct MakeControlsCase {
    sized: ComputeSizeCase,
    more_items: i16,
}

/// Matches `oracle/groups/window_system.c`: the text and the first id of the items a case of
/// `Popup_make_controls` gives besides its script's.
const MORE_ITEM_TEXT: &[u8] = b"x";
const FIRST_MORE_ITEM_ID: i16 = 100;

impl MakeControlsCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = self.sized.oracle_input();
        bytes.extend(self.more_items.to_le_bytes());
        bytes
    }

    /// The game, the system and the popup sized, and whether it was: `Popup_draw` makes
    /// controls only for a popup with something to show.
    fn sized(&self) -> (Game, NotingSystem, Popup, bool) {
        let sized = &self.sized;
        let mut game = sized.game();
        game.main_window.window = MADE_CONTROLS_OWNER;
        game.popup_parent = MAIN_WINDOW_OBJECT;
        let mut system = NotingSystem {
            desktop: sized.desktop,
            picture_widths: Some(frame_picture_width),
            picture_heights: Some(frame_picture_height),
            ..script_system(&sized.script)
        };
        let mut popup = sized.popup(&mut system);
        let font = popup.font;
        for item in 0..self.more_items {
            let id = FIRST_MORE_ITEM_ID + item;
            popup_item(&mut system, &mut popup, &font, MORE_ITEM_TEXT, id);
        }
        let is_sized = popup_compute_size(&game, &mut system, &mut popup) == SIZED;
        (game, system, popup, is_sized)
    }

    fn ported_answer(&self) -> Vec<u8> {
        let (mut game, mut system, mut popup, _) = self.sized();
        popup_make_window(&game, &mut system, &mut popup);
        let look = &mut game.control_look;
        look.control_font = FONT_BEFORE_MAKING;
        look.button_font = FONT_BEFORE_MAKING;
        look.default_font = FONT_BEFORE_MAKING;
        look.editbox_font = FONT_BEFORE_MAKING;
        system.calls.clear();
        let mut controls = Controls::default();
        popup_make_controls(&mut game, &mut system, &mut controls, &mut popup);
        let mut bytes = made_controls_answer(&game, &controls, &popup);
        extend_with_calls(&mut bytes, &system);
        bytes
    }
}

/// The most radio buttons a popup shows, and the flags that make its items check boxes and
/// a list.
const MOST_SHOWN_RADIO_BUTTONS: i16 = 40;
const CHECK_BOXES_FLAG: i16 = 4;
const HAS_LIST_FLAG: i16 = 0x1000;

/// Marks on the items of a popup: greyed, checked, chosen, and an item without text.
const ITEM_MARKS: [Step; 6] = [
    Step::GreyItem(0, 1),
    Step::GreyItem(2, 1),
    Step::CheckItem(0, 1),
    Step::CheckItem(1, 1),
    Step::ChooseItem(1),
    Step::AddItem(b"", 3),
];

fn random_make_controls_case(dice: &mut Dice) -> MakeControlsCase {
    let mut sized = random_compute_size_case(dice);
    while sized.script.steps.len() < SCRIPT_STEPS && dice.one_in(2) {
        sized.script.steps.push(dice.pick(&ITEM_MARKS));
    }
    if dice.one_in(10) {
        sized.script.flags |= CONTROLS_MADE_FLAG;
    }
    MakeControlsCase {
        sized,
        more_items: 0,
    }
}

/// Popups of radio buttons, check boxes and lists with as many items as fit among radio
/// buttons, and one more, which they are cut to: past that, see `B102`.
fn popups_of_many_items(dice: &mut Dice) -> Vec<MakeControlsCase> {
    let mut cases = Vec::new();
    for more_items in [
        MOST_SHOWN_RADIO_BUTTONS - 1,
        MOST_SHOWN_RADIO_BUTTONS,
        MOST_SHOWN_RADIO_BUTTONS + 1,
    ] {
        for flags in [0, CHECK_BOXES_FLAG, HAS_LIST_FLAG] {
            let mut sized = random_compute_size_case(dice);
            sized.script.steps.clear();
            sized.script.flags = flags;
            sized.script.arena_avail = ARENA_BYTES as u16;
            cases.push(MakeControlsCase { sized, more_items });
        }
    }
    cases
}

#[test]
fn popup_make_controls_matches_the_original() {
    let mut dice = Dice(0x35aa);
    let mut cases: Vec<MakeControlsCase> = (0..4000)
        .map(|_| random_make_controls_case(&mut dice))
        .collect();
    cases.extend(popups_of_many_items(&mut dice));
    cases.retain(|case| case.sized().3);
    let oracle_input: Vec<u8> = cases
        .iter()
        .flat_map(MakeControlsCase::oracle_input)
        .collect();
    let ported_results: Vec<u8> = cases
        .iter()
        .flat_map(MakeControlsCase::ported_answer)
        .collect();
    assert_matches_original("Popup_make_controls", &oracle_input, &ported_results);
}

/// How a case of `Popup_close` closes its popup. Matches `oracle/groups/window_system.c`.
#[derive(Clone, Copy)]
enum Closing {
    Once = 0,
    InAWindowNotItsOwn = 1,
    Twice = 2,
    BeforeShown = 3,
}

const CLOSINGS: [Closing; 4] = [
    Closing::Once,
    Closing::InAWindowNotItsOwn,
    Closing::Twice,
    Closing::BeforeShown,
];

/// Matches `oracle/groups/window_system.c`: the system window the first control along a
/// popup's chain is given before it is closed, and each after it one more, so that the
/// order they are let go of in shows.
const FIRST_NUMBERED_CONTROL_WINDOW: i16 = 0x700;

fn number_control_windows(controls: &mut Controls, popup: &Popup) {
    let mut address = popup.window.dialog.first_control;
    let mut system_window = FIRST_NUMBERED_CONTROL_WINDOW;
    while let Some(control) = controls.get(address).copied() {
        controls.keep_at(
            address,
            Control {
                system_window,
                ..control
            },
        );
        system_window += 1;
        address = control.next;
    }
}

/// A case of `Popup_close`: a popup, with its window and controls made unless it is closed
/// before it is shown, closed.
struct CloseCase {
    made: MakeControlsCase,
    closing: Closing,
}

impl CloseCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut bytes = self.made.oracle_input();
        bytes.extend((self.closing as i16).to_le_bytes());
        bytes
    }

    fn ported_answer(&self) -> Vec<u8> {
        let (mut game, mut system, mut popup, _) = self.made.sized();
        let mut controls = Controls::default();
        if !matches!(self.closing, Closing::BeforeShown) {
            popup_make_window(&game, &mut system, &mut popup);
            popup_make_controls(&mut game, &mut system, &mut controls, &mut popup);
            number_control_windows(&mut controls, &popup);
        }
        let shown = popup.clone();
        if let Closing::InAWindowNotItsOwn = self.closing {
            popup.flags |= LEAVES_WINDOW_FLAG;
        }
        system.calls.clear();
        system.memory_unlocks = 0;
        popup_close(&mut game, &mut system, &mut controls, &mut popup);
        if let Closing::Twice = self.closing {
            popup_close(&mut game, &mut system, &mut controls, &mut popup);
        }
        let still_held = [
            popup.window_object.is_some(),
            popup.radios.is_some(),
            popup.check_boxes.is_some(),
            popup.edit_boxes.is_some(),
            popup.button_controls.is_some(),
            popup.list_box.is_some(),
            popup.regions.is_some(),
            game.popup_is_current,
        ];
        let first_control_left = match popup.window_object {
            Some(_) => popup_control_name(&shown, popup.window.dialog.first_control),
            None => 0,
        };
        let mut bytes = popup.flags.to_le_bytes().to_vec();
        for held in still_held {
            bytes.extend(i16::from(held).to_le_bytes());
        }
        bytes.extend(first_control_left.to_le_bytes());
        extend_with_calls(&mut bytes, &system);
        bytes
    }
}

#[test]
fn popup_close_matches_the_original() {
    let mut dice = Dice(0xc105);
    let mut made: Vec<MakeControlsCase> = (0..1500)
        .map(|_| random_make_controls_case(&mut dice))
        .collect();
    made.extend(popups_of_many_items(&mut dice));
    made.retain(|case| case.sized().3);
    let cases: Vec<CloseCase> = made
        .into_iter()
        .map(|made| CloseCase {
            closing: dice.pick(&CLOSINGS),
            made,
        })
        .collect();
    let oracle_input: Vec<u8> = cases.iter().flat_map(CloseCase::oracle_input).collect();
    let ported_results: Vec<u8> = cases.iter().flat_map(CloseCase::ported_answer).collect();
    assert_matches_original("Popup_close", &oracle_input, &ported_results);
}
