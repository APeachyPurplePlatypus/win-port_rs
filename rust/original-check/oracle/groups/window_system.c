/* window_system.c -- oracle runners for the game's calls on the system's windows, menus,
 * fonts, keys and mouse and on the events waiting for them.
 *
 * The system's routines are stood in for here: each stand-in notes that it was called and
 * with what, and a runner writes those notes after what the original routine gives.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"
#include "records.h"
#include "misc.h"

typedef unsigned int far_ref;

#define TITLE_BYTES 16
#define NOTED_CALLS 160
#define LISTED_WINDOWS 8
#define FIRST_LISTED_WINDOW 300

enum system_call {
    DO_ALL_TASKS = 1,
    DO_TASK,
    FLUSH_INPUT,
    WAIT_TICKS,
    SHOW_WINDOW,
    HIDE_WINDOW,
    SET_FOCUS,
    CENTER_WINDOW,
    ENABLE_WINDOW,
    SET_BACKGROUND,
    SET_WINDOW_TITLE,
    VALIDATE_RECT,
    DISPOSE_WINDOW,
    SET_WINDOW_ICON,
    SET_DRAG_HEIGHT,
    IS_WINDOW_MINIMIZED,
    SHOW_CONTROL,
    HIDE_CONTROL,
    INVALIDATE_CONTROL,
    SUB_MENU,
    DELETE_MENU_ITEM,
    ENABLE_MENU_ITEM,
    IS_KEY_PRESSED,
    MOUSE_POSITION,
    WAIT_MOUSE_BUTTON,
    SCROLL_RANGE,
    TEXT_LENGTH,
    LINE_HEIGHT,
    DESKTOP_SIZE,
    IS_LEFT_BUTTON_DOWN,
    IS_WINDOW_MAXIMIZED,
    MAXIMIZE_WINDOW,
    RESTORE_WINDOW,
    FIT_WINDOW,
    PARENT_SIZE,
    WINDOW_SIZE,
    SET_CURSOR,
    SET_CURSOR_BY_ID,
    SET_MENU_ITEM_TEXT,
    SET_SCROLL_BAR_RANGE,
    COPY_FROM_PORT,
    COPY_ONTO_SCREEN,
    FOCUS_AT_OR_AFTER,
    HANDLER_CALLED,
    SET_SCROLL_BAR_PLACE,
    MOVE_CONTROL,
    SET_WINDOW_MENU,
    SHOW_MENU_BAR,
    SET_CLIENT_SIZE,
    SET_WINDOW_CURSOR,
    CLIENT_HEIGHT,
    CLIENT_WIDTH,
    MINIMIZE_WINDOW,
    MOVE_WINDOW,
    CAPTURE_MOUSE,
    RELEASE_MOUSE,
    DRAW_MENU_BAR,
    INIT_MENU,
    LOAD_CURSOR,
    INSERT_MENU_ITEM,
    INSERT_MENU_ITEM_NEXT_ID,
    TRACK_POPUP_MENU,
    SCROLL_BAR_RANGE,
    SET_TEXT_COLOR,
    DRAW_TEXT,
    FILL_AREA,
    DRAW_LINE,
    DRAW_SPRITE,
    DRAW_SPRITE_SHAPE,
    SET_SPRITE_SCALE,
    COPY_ONTO_PORT,
    DRAW_RECT,
    FRAME_INFO_RECT,
    KEEP_CURSOR,
    SELECT_PALETTE,
    SET_EDIT_LIMIT,
    INIT_PORT,
    INIT_PORT_SIZED,
    COPY_WINDOW_TEXT,
    INIT_SCROLL_BAR,
    EXTRACT_SPRITE,
    INIT_REGION,
    INIT_CHECK_BOX,
    INIT_EDIT_BOX,
    INIT_LIST_BOX,
    SET_CONTROL_TEXT,
    TEXT_ROW_AREA,
    LOAD_PICTURE,
    DISPOSE_PORT,
    INIT_IMAGE_BUTTON,
    SYNC_PORT_COLORS,
    BUILD_RADIO_BUTTONS,
    COPY_LIST_LINE,
    ADD_LIST_LINE,
    COPY_PICKED_LIST_LINE,
    /* Noted only by the port: this group's stand-in for the disc player is the music
     * group's. */
    PLAY_CD_TRACK,
    SET_CLIP,
    RESET_CLIP,
    GET_SPRITE_SCALE,
    FILL_PORT,
    COPY_SPRITE_ONTO,
    CHANGE_SPRITE_COLOR,
    SET_HOT_SPOT,
    GET_CLIP,
    COPY_SPRITE_ONTO_AT,
    INIT_SPRITE_SIZED,
    DRAW_RAISED_RECT,
    TYPE_FONT,
    TEXT_HEIGHT,
    RELEASE_FONT,
    DESTROY_CURSOR,
    DESTROY_MENU,
    APPEND_MENU_ITEM,
    APPEND_SUB_MENU_ITEM,
    DELETE_MENU_ITEM_BY_ID,
    CLOSE_CONTROL,
    DISPOSE_BUTTON,
    DISPOSE_CHECK_BOX,
    DISPOSE_REGION,
    RELEASE_SCROLL_BAR,
    RELEASE_EDIT_BOX,
    RELEASE_LIST_BOX,
    RELEASE_IMAGE_BUTTON,
    INIT_BUTTON,
    INIT_SPRITE,
    DISABLE_PARENT,
    ENABLE_PARENT,
    OPEN_CURTAIN,
    CURTAIN_UNCOVERS,
    FILL_GAME_PALETTE,
    DISPOSE_RADIO_BUTTONS,
    IS_RIGHT_BUTTON_DOWN,
    CREATE_WINDOW,
    ATTACH_OBJECT,
    CREATE_FILM_WINDOW,
    SUBCLASS_WINDOW,
    HIDE_MENU_BAR,
    SUBCLASS_DIALOG,
    SUBCLASS_PORT,
    COPY_PALETTE_COLORS,
    MAKE_PALETTE,
    DELETE_PALETTE,
    GET_HOT_SPOT,
    WIPE_ROWS_PASS,
    SET_PIXEL,
    LOCK_PORT,
    UNLOCK_PORT,
    PAUSE_CD,
    UNPAUSE_CD,
    OPEN_CD_TRAY,
    CLOSE_CD_TRAY,
    PUSH_BUTTON,
    CLICK_CHECK_BOX,
    CLICK_RADIO_BUTTON,
    SET_GAME_PALETTE_COLOR,
    LOAD_GAME_PALETTE,
    DISABLE_LOW_MEMORY_CHECK,
};

/* One call on the system: which, for which window, the numbers it was given (a handle
 * first where it was given one), the 32-bit number it was given, the text it was given,
 * and the area it was given if it was given one. What a call is not given is nought. */
struct noted_call {
    unsigned char call;
    far_ref window;
    i16 numbers[3];
    far_ref long_number;
    char title[TITLE_BYTES];
    unsigned char has_area;
    i16 edges[4];
} __attribute__((packed));

/* case: a window object's window (32-bit) and whether it takes no input (one byte); the
 *       three numbers (16-bit each), the 32-bit number, the text in TITLE_BYTES bytes ended
 *       by a zero byte, whether there is an area (one byte) and the area's four edges
 *       (16-bit each) a routine may be given; the handle of the control, button, menu and
 *       font (16-bit); whether the button can be pressed (16-bit); how many windows the
 *       list counts (16-bit); the desktop's four edges, and the two numbers the system
 *       gives for the mouse and for a scroll bar (16-bit each); what the system gives back
 *       where it gives one number back (32-bit)
 *
 * A game window is given the window object's window and whether it takes no input; the
 * 32-bit number is the surface of its drawing port, and the desktop the port's bounds. */
struct system_case {
    far_ref window;
    signed char disabled;
    i16 numbers[3];
    far_ref long_number;
    char title[TITLE_BYTES];
    unsigned char has_area;
    i16 edges[4];
    i16 handle;
    i16 enabled;
    i16 list_count;
    i16 desktop[4];
    i16 pair[2];
    far_ref system_answer;
} __attribute__((packed));

static struct system_case given;
static DialogWin window_object;
static DlgControl control;
static SButton button;
static MenuClass menu;
static Font font;
static Popup popup;
static ListItem listed[LISTED_WINDOWS];
static ListWin list;
static RECT given_area;
static GameWin game_window;
static struct noted_call noted[NOTED_CALLS];
static unsigned char calls_made;

extern long ticks_to_report;

/* The main window, which shift_key hands on unread. */
__attribute__((weak)) MainWin g_main_win;
/* The colony screen's window record, whose window try_to_set_job hands on. */
__attribute__((weak)) DialogWin g_colony_win_rec;
/* The menus FreezeMenus greys commands of. */
__attribute__((weak)) MenuClass g_menu_owner;

/* A runner whose routine makes more calls than are noted may note only those from
 * first_call_noted on, up to as many as are noted, and count only those. */
static int noting_a_stretch;
static int first_call_noted;
static int calls_passed_over;

static struct noted_call *note_call(enum system_call call, void *window)
{
    static struct noted_call beyond_the_notes;
    struct noted_call *note = calls_made < NOTED_CALLS ? &noted[calls_made] : &beyond_the_notes;

    if (noting_a_stretch && (calls_passed_over < first_call_noted || calls_made >= NOTED_CALLS)) {
        calls_passed_over++;
        return &beyond_the_notes;
    }
    calls_made++;
    note->call = call;
    note->window = (far_ref)window;
    return note;
}

static void note_text(struct noted_call *note, const char *text)
{
    int position;

    for (position = 0; position < TITLE_BYTES - 1 && text[position] != 0; position++)
        note->title[position] = text[position];
}

__attribute__((weak)) void MSDoAllTasks(void) { note_call(DO_ALL_TASKS, 0); }
__attribute__((weak)) void MSFlushInput(void) { note_call(FLUSH_INPUT, 0); }
__attribute__((weak)) void DisableLowMemoryCheck(void) { note_call(DISABLE_LOW_MEMORY_CHECK, 0); }
__attribute__((weak)) void MSShowWindow(MSWin *window) { note_call(SHOW_WINDOW, window); }
__attribute__((weak)) void MSHideWindow(MSWin *window) { note_call(HIDE_WINDOW, window); }
__attribute__((weak)) void MSSetFocus(MSWin *window) { note_call(SET_FOCUS, window); }

/* A runner may watch each task handled, to do what a handler would. */
static void (*do_task_listener)(struct noted_call *note);

__attribute__((weak)) int MSDoTask(void)
{
    struct noted_call *note = note_call(DO_TASK, 0);

    if (do_task_listener)
        do_task_listener(note);
    return (i16)given.system_answer;
}

__attribute__((weak)) void disable_parent(MSWin *window) { note_call(DISABLE_PARENT, window); }
__attribute__((weak)) void enable_parent(MSWin *window) { note_call(ENABLE_PARENT, window); }

__attribute__((weak)) void MSWaitTicks(int ticks)
{
    note_call(WAIT_TICKS, 0)->numbers[0] = ticks;
}

__attribute__((weak)) void MSCenterWindow(MSWin *window, int dx, int dy)
{
    struct noted_call *note = note_call(CENTER_WINDOW, window);

    note->numbers[0] = dx;
    note->numbers[1] = dy;
}

__attribute__((weak)) void MSEnableWindow(void *window, int on)
{
    note_call(ENABLE_WINDOW, window)->numbers[0] = on;
}

__attribute__((weak)) void MSSetBackground(MSWin *window, char index)
{
    note_call(SET_BACKGROUND, window)->numbers[0] = (unsigned char)index;
}

__attribute__((weak)) void MSSetWinTitle(MSWin *window, const char *title)
{
    note_text(note_call(SET_WINDOW_TITLE, window), title);
}

__attribute__((weak)) void MSValidRect(MSWin *window, RECT *area)
{
    struct noted_call *note = note_call(VALIDATE_RECT, window);

    if (area == 0)
        return;
    note->has_area = 1;
    note->edges[0] = area->left;
    note->edges[1] = area->top;
    note->edges[2] = area->right;
    note->edges[3] = area->bottom;
}

static void note_area(struct noted_call *note, const RECT *area)
{
    if (area == 0)
        return;
    note->has_area = 1;
    note->edges[0] = area->left;
    note->edges[1] = area->top;
    note->edges[2] = area->right;
    note->edges[3] = area->bottom;
}

/* The colours are noted by a sum of their bytes, each added to 31 times the sum before it.
 * A table other than the game's palette is noted by its address. */
#define BYTES_OF_A_COLOR 3

__attribute__((weak)) CTable g_game_palette;

/* Whether colours set into a palette are noted: a runner may leave out a setting the port
 * does not make. */
static int palette_fills_noted = 1;

__attribute__((weak)) void CTable_Fill(CTable *table, int first, int count, unsigned char *rgb)
{
    struct noted_call *note;
    unsigned short sum = 0;
    int place;

    if (!palette_fills_noted)
        return;
    note = note_call(FILL_GAME_PALETTE, 0);

    for (place = 0; place < count * BYTES_OF_A_COLOR; place++)
        sum = (unsigned short)(sum * 31 + rgb[place]);
    if (table != &g_game_palette)
        note->long_number = (far_ref)table;
    note->numbers[0] = first;
    note->numbers[1] = count;
    note->numbers[2] = (i16)sum;
}

/* A colour's byte copied from a palette is the palette's handle, three times the first
 * colour and the byte's place added up. */
__attribute__((weak)) void CTable_CopyRawColors(CTable *table, unsigned char *colors, int first,
                                                 int count)
{
    struct noted_call *note = note_call(COPY_PALETTE_COLORS, 0);
    int place;

    note->numbers[0] = first;
    note->numbers[1] = count;
    note->numbers[2] = (i16)table->hpal;
    for (place = 0; place < count * BYTES_OF_A_COLOR; place++)
        colors[place] = (unsigned char)(table->hpal + first * BYTES_OF_A_COLOR + place);
}

__attribute__((weak)) void wing_curtain_open_h_at(GrafRec *covering, GrafRec *uncovered,
                                                 MSWin *window, RECT *area, int across, int down,
                                                 int step)
{
    struct noted_call *note = note_call(OPEN_CURTAIN, window);

    note->long_number = (far_ref)covering;
    note->numbers[0] = across;
    note->numbers[1] = down;
    note->numbers[2] = step;
    note_area(note, area);
    note_call(CURTAIN_UNCOVERS, uncovered);
}

/* A size the system gives is the case's desktop. */
/* Where a runner sets these, the system answers a maximized window and a window's size
 * with them, and not with the case's one answer and the desktop. */
static int maximized_differs;
static i16 maximized_answer;
static int window_size_differs;
static i16 window_size_answer[4];

static void give_size(RECT *size)
{
    size->left = given.desktop[0];
    size->top = given.desktop[1];
    size->right = given.desktop[2];
    size->bottom = given.desktop[3];
}

__attribute__((weak)) int MSLButtonDown(void)
{
    note_call(IS_LEFT_BUTTON_DOWN, 0);
    return (i16)given.system_answer;
}

__attribute__((weak)) int mouse_right_down_1078_2cfb(void)
{
    note_call(IS_RIGHT_BUTTON_DOWN, 0);
    return (i16)given.system_answer;
}

__attribute__((weak)) int MSIsWindowMaximized(MSWin *window)
{
    note_call(IS_WINDOW_MAXIMIZED, window);
    return maximized_differs ? maximized_answer : (i16)given.system_answer;
}

__attribute__((weak)) void MSMaximizeWindow(MSWin *window) { note_call(MAXIMIZE_WINDOW, window); }
__attribute__((weak)) void MSRestoreWindow(MSWin *window) { note_call(RESTORE_WINDOW, window); }

__attribute__((weak)) void MSFitWindow(MSWin *window, RECT *area)
{
    note_area(note_call(FIT_WINDOW, window), area);
}

/* Noted as two calls: the port's surface with the area copied from, then the window
 * object's window with the area copied onto. */
__attribute__((weak)) void CopyToScreen(GRPort *port, Screen *screen, RECT *source,
                                        RECT *destination)
{
    note_area(note_call(COPY_FROM_PORT, port->win), source);
    note_area(note_call(COPY_ONTO_SCREEN, screen->win), destination);
}

__attribute__((weak)) void MSGetSizeParent(MSWin *window, RECT *size)
{
    note_call(PARENT_SIZE, window);
    give_size(size);
}

__attribute__((weak)) void MSGetWinSize(MSWin *window, RECT *size)
{
    note_call(WINDOW_SIZE, window);
    if (!window_size_differs) {
        give_size(size);
        return;
    }
    size->left = window_size_answer[0];
    size->top = window_size_answer[1];
    size->right = window_size_answer[2];
    size->bottom = window_size_answer[3];
}

__attribute__((weak)) void MSSetCursor(MSWin *window, int cursor, int now)
{
    struct noted_call *note = note_call(SET_CURSOR, window);

    note->numbers[0] = cursor;
    note->numbers[1] = now;
}

__attribute__((weak)) void MSSetCursor_id(MSWin *window, int id)
{
    note_call(SET_CURSOR_BY_ID, window)->numbers[0] = id;
}

__attribute__((weak)) void MSModifyMenu(unsigned handle, long id, char *text)
{
    struct noted_call *note = note_call(SET_MENU_ITEM_TEXT, 0);

    note->numbers[0] = handle;
    note->long_number = (far_ref)id;
    note_text(note, text);
}

__attribute__((weak)) void scroll_set_range(int handle, int least, int greatest)
{
    struct noted_call *note = note_call(SET_SCROLL_BAR_RANGE, 0);

    note->numbers[0] = handle;
    note->numbers[1] = least;
    note->numbers[2] = greatest;
}

__attribute__((weak)) void scroll_set_pos(int handle, int place)
{
    struct noted_call *note = note_call(SET_SCROLL_BAR_PLACE, 0);

    note->numbers[0] = handle;
    note->numbers[1] = place;
}

__attribute__((weak)) void move_hwnd_keeping_size(unsigned handle, int x, int y)
{
    struct noted_call *note = note_call(MOVE_CONTROL, 0);

    note->numbers[0] = handle;
    note->numbers[1] = x;
    note->numbers[2] = y;
}

__attribute__((weak)) void win_set_menu(MSWin *window, unsigned menu_handle)
{
    note_call(SET_WINDOW_MENU, window)->numbers[0] = menu_handle;
}

__attribute__((weak)) void win_set_client_size_1078_2059(MSWin *window, int width, int height)
{
    struct noted_call *note = note_call(SET_CLIENT_SIZE, window);

    note->numbers[0] = width;
    note->numbers[1] = height;
}

__attribute__((weak)) void win_set_cursor_1078_2986(MSWin *window, int cursor_handle)
{
    note_call(SET_WINDOW_CURSOR, window)->numbers[0] = cursor_handle;
}

__attribute__((weak)) void win_set_cursor_1078_28e4(MSWin *window, int cursor_handle, int now)
{
    struct noted_call *note = note_call(KEEP_CURSOR, window);

    note->numbers[0] = cursor_handle;
    note->numbers[1] = now;
}

__attribute__((weak)) void win_select_palette_1078_279f(MSWin *window, int palette)
{
    note_call(SELECT_PALETTE, window)->numbers[0] = palette;
}

__attribute__((weak)) void win_send_415(unsigned handle, unsigned limit)
{
    struct noted_call *note = note_call(SET_EDIT_LIMIT, 0);

    note->numbers[0] = handle;
    note->numbers[1] = limit;
}

__attribute__((weak)) int win_client_height_1078_241a(MSWin *window)
{
    note_call(CLIENT_HEIGHT, window);
    return (i16)given.system_answer;
}

__attribute__((weak)) int win_client_width_1078_23db(MSWin *window)
{
    note_call(CLIENT_WIDTH, window);
    return (i16)given.system_answer;
}

__attribute__((weak)) void win_minimize(MSWin *window) { note_call(MINIMIZE_WINDOW, window); }

__attribute__((weak)) void win_move_to_1078_1ff8(MSWin *window, int left, int top)
{
    struct noted_call *note = note_call(MOVE_WINDOW, window);

    note->numbers[0] = left;
    note->numbers[1] = top;
}

__attribute__((weak)) void win_set_capture(MSWin *window) { note_call(CAPTURE_MOUSE, window); }

/* The system's call reads nothing of what it is handed. */
__attribute__((weak)) void win_release_capture(void *unused) { note_call(RELEASE_MOUSE, 0); }

__attribute__((weak)) void MSDrawMenuBar(MSWin *window) { note_call(DRAW_MENU_BAR, window); }

__attribute__((weak)) unsigned MSInitMenu(unsigned id)
{
    note_call(INIT_MENU, 0)->numbers[0] = id;
    return (u16)given.system_answer;
}

__attribute__((weak)) unsigned MSLoadCursor(unsigned id)
{
    note_call(LOAD_CURSOR, 0)->numbers[0] = id;
    return (u16)given.system_answer;
}

static struct noted_call *note_menu_item(int call, unsigned handle, int position, int item,
                                         const char *text)
{
    struct noted_call *note = note_call(call, 0);

    note->numbers[0] = handle;
    note->numbers[1] = position;
    note->numbers[2] = item;
    note_text(note, text);
    return note;
}

/* The item's id is 16 bits in the 1995 program. */
__attribute__((weak)) void menu_insert_1070_d855(unsigned handle, int position, int item,
                                                 const char *text, unsigned id)
{
    note_menu_item(INSERT_MENU_ITEM, handle, position, item, text)->long_number = (u16)id;
}

__attribute__((weak)) void menu_insert_auto_id(unsigned handle, int position, int item,
                                               const char *text)
{
    note_menu_item(INSERT_MENU_ITEM_NEXT_ID, handle, position, item, text);
}

/* An item's id is 16 bits in the 1995 program. */
__attribute__((weak)) void MSAppendMenu(unsigned handle, char *text, unsigned id)
{
    struct noted_call *note = note_call(APPEND_MENU_ITEM, 0);

    note->numbers[0] = handle;
    note->numbers[1] = id;
    note_text(note, text);
}

__attribute__((weak)) void MSAppendMenuItem(unsigned handle, int position, char *text, unsigned id)
{
    note_menu_item(APPEND_SUB_MENU_ITEM, handle, position, id, text);
}

__attribute__((weak)) void MSDeleteMenu(unsigned handle, unsigned id)
{
    struct noted_call *note = note_call(DELETE_MENU_ITEM_BY_ID, 0);

    note->numbers[0] = handle;
    note->numbers[1] = id;
}

__attribute__((weak)) void MSTrackPopupMenu(unsigned handle, MSWin *window, int x, int y)
{
    struct noted_call *note = note_call(TRACK_POPUP_MENU, window);

    note->numbers[0] = handle;
    note->numbers[1] = x;
    note->numbers[2] = y;
}

__attribute__((weak)) void scroll_get_range(int handle, int *least, int *greatest)
{
    note_call(SCROLL_BAR_RANGE, 0)->numbers[0] = handle;
    *least = given.pair[0];
    *greatest = given.pair[1];
}

__attribute__((weak)) void *MSDisposeWindow(MSWin *window)
{
    note_call(DISPOSE_WINDOW, window);
    return (void *)given.system_answer;
}

/* The window object Screen_Init makes a window for, and where the port keeps it. */
static Screen initialised_screen;
#define INITIALISED_SCREEN_AT 0x1060a4d4u
#define NOT_THE_INITIALISED_SCREEN 0xffffffffu

/* The place is noted as the area's edges: across, down, wide and high. */
static MSWin *note_window_made(enum system_call call, char *title, unsigned flag_word, int x,
                               int y, int w, int h, MSWin *parent)
{
    struct noted_call *note = note_call(call, parent);

    note->numbers[0] = flag_word;
    note_text(note, title);
    note->has_area = 1;
    note->edges[0] = x;
    note->edges[1] = y;
    note->edges[2] = w;
    note->edges[3] = h;
    return (MSWin *)given.system_answer;
}

__attribute__((weak)) MSWin *create_MSWindowClass_window(char *title, unsigned flag_word, int x,
                                                         int y, int w, int h, MSWin *parent)
{
    return note_window_made(CREATE_WINDOW, title, flag_word, x, y, w, h, parent);
}

__attribute__((weak)) MSWin *create_MSMovieClass_window(char *title, unsigned flag_word, int x,
                                                        int y, int w, int h, MSWin *parent)
{
    return note_window_made(CREATE_FILM_WINDOW, title, flag_word, x, y, w, h, parent);
}

/* The window object a runner has a window made for, which is at INITIALISED_SCREEN_AT. */
static void *object_initialised = &initialised_screen;

/* The window that covers the desktop, which OpenBackdrop makes with `new`. */
extern EventWin *g_backdrop_win;
#define BACKDROP_OBJECT_AT 0x81000000u
/* The window object a popup makes with `new`. */
#define POPUP_WINDOW_AT 0x84000000u

/* The game window object a runner has a window made for, also at INITIALISED_SCREEN_AT,
 * whose dialog part is object_initialised; none outside such a runner. */
static char *game_window_initialised;

/* The window as large as the desktop of the window object SuperWin_Init is given, and how
 * far into that object the original keeps it. */
static void *super_backdrop_initialised;
#define SUPER_BACKDROP_OFFSET 0xc4

/* A game window object a routine keeps on its stack, which a runner cannot point to before
 * the routine runs: while a runner adopts one, the first window object the system is handed
 * that is no other is taken as its dialog part, and the object, whose drawing port is its
 * first part, is taken to be at STACK_WINDOW_AT. */
static int adopting_a_stack_window;
static void *adopted_dialog_part;
#define STACK_WINDOW_AT 0x82000000u
/* The same for a window object that shows a picture over the desktop, whose part as large
 * as the desktop is the first window object the system is handed. */
static int adopting_a_stack_super_window;
static char *adopted_super_window;

/* Where the original keeps the opening's window, an object of its data. */
#define OPENING_WINDOW_AT 0x001d11eau

/* The popup a routine keeps on its stack, as popup_ask does: while a runner asks for one,
 * each window object the system attaches a window to that is no other is taken as the
 * dialog part of that popup's window, which is at POPUP_WINDOW_AT as the runners' own
 * popup's is. */
static int asking_a_stack_popup;
static char *asked_dialog_part;

static far_ref where_object_is(void *object)
{
    if (object == (void *)&g_opening_win)
        return OPENING_WINDOW_AT;
    if (object == (char *)&g_opening_win + PORT_DIALOG_BASE)
        return OPENING_WINDOW_AT + PORT_DIALOG_BASE;
    if (object != 0 && object == super_backdrop_initialised)
        return INITIALISED_SCREEN_AT + SUPER_BACKDROP_OFFSET;
    if (game_window_initialised != 0 && object == game_window_initialised)
        return INITIALISED_SCREEN_AT;
    if (game_window_initialised != 0 && object == object_initialised)
        return INITIALISED_SCREEN_AT + PORT_DIALOG_BASE;
    if (object == object_initialised)
        return INITIALISED_SCREEN_AT;
    if (object != 0 && object == (void *)g_backdrop_win)
        return BACKDROP_OBJECT_AT;
    if (object != 0 && object == (void *)popup.win)
        return POPUP_WINDOW_AT;
    if (object != 0 && popup.win != 0 && object == (char *)popup.win + PORT_DIALOG_BASE)
        return POPUP_WINDOW_AT + PORT_DIALOG_BASE;
    if (asked_dialog_part != 0 && object == asked_dialog_part)
        return POPUP_WINDOW_AT + PORT_DIALOG_BASE;
    if (asked_dialog_part != 0 && (char *)object == asked_dialog_part - PORT_DIALOG_BASE)
        return POPUP_WINDOW_AT;
    if (adopting_a_stack_super_window && object != 0) {
        int offset;

        if (adopted_super_window == 0)
            adopted_super_window = (char *)object - SUPER_BACKDROP_OFFSET;
        offset = (int)((char *)object - adopted_super_window);
        if (offset == 0 || offset == PORT_DIALOG_BASE || offset == SUPER_BACKDROP_OFFSET)
            return STACK_WINDOW_AT + offset;
    }
    if (adopting_a_stack_window && object != 0) {
        if (adopted_dialog_part == 0)
            adopted_dialog_part = object;
        if (object == adopted_dialog_part)
            return STACK_WINDOW_AT + PORT_DIALOG_BASE;
        if ((char *)object == (char *)adopted_dialog_part - PORT_DIALOG_BASE)
            return STACK_WINDOW_AT;
    }
    return NOT_THE_INITIALISED_SCREEN;
}

__attribute__((weak)) void set_hwnd_object(void *object, MSWin *window)
{
    if (asking_a_stack_popup && where_object_is(object) == NOT_THE_INITIALISED_SCREEN)
        asked_dialog_part = object;
    note_call(ATTACH_OBJECT, window)->long_number = where_object_is(object);
}

__attribute__((weak)) void subclass_control_1070_67dd(void *object, MSWin *window)
{
    note_call(SUBCLASS_WINDOW, window)->long_number = where_object_is(object);
}

__attribute__((weak)) void subclass_control_1070_8f26(void *object, MSWin *window)
{
    note_call(SUBCLASS_DIALOG, window)->long_number = where_object_is(object);
}

__attribute__((weak)) void subclass_control_1070_a0e2(void *object, MSWin *window)
{
    note_call(SUBCLASS_PORT, window)->long_number = where_object_is(object);
}

__attribute__((weak)) void win_set_icon_1078_2832(MSWin *window, int icon)
{
    note_call(SET_WINDOW_ICON, window)->numbers[0] = icon;
}

__attribute__((weak)) void win_set_drag_height_1078_2aef(MSWin *window, int drag_height)
{
    note_call(SET_DRAG_HEIGHT, window)->numbers[0] = drag_height;
}

__attribute__((weak)) int MSIsWindowMinimized(MSWin *window)
{
    note_call(IS_WINDOW_MINIMIZED, window);
    return (i16)given.system_answer;
}

__attribute__((weak)) void show_hwnd(int handle)
{
    note_call(SHOW_CONTROL, 0)->numbers[0] = handle;
}

__attribute__((weak)) void hide_hwnd(int handle)
{
    note_call(HIDE_CONTROL, 0)->numbers[0] = handle;
}

__attribute__((weak)) void invalidate_hwnd(int handle)
{
    note_call(INVALIDATE_CONTROL, 0)->numbers[0] = handle;
}

__attribute__((weak)) unsigned MSGetSubMenu(unsigned handle, int position)
{
    struct noted_call *note = note_call(SUB_MENU, 0);

    note->numbers[0] = handle;
    note->numbers[1] = position;
    return (u16)given.system_answer;
}

__attribute__((weak)) void MSDeleteMenuItem(unsigned handle, int position, int item)
{
    struct noted_call *note = note_call(DELETE_MENU_ITEM, 0);

    note->numbers[0] = handle;
    note->numbers[1] = position;
    note->numbers[2] = item;
}

__attribute__((weak)) void menu_enable_item(unsigned handle, unsigned long id, char enable)
{
    struct noted_call *note = note_call(ENABLE_MENU_ITEM, 0);

    note->numbers[0] = handle;
    note->numbers[1] = (signed char)enable;
    note->long_number = (far_ref)id;
}

__attribute__((weak)) int MSKeyPressed(int kind)
{
    note_call(IS_KEY_PRESSED, 0)->numbers[0] = kind;
    return (i16)given.system_answer;
}

/* A runner may hold the mouse's button down for as many looks at the mouse as its script
 * has left, each giving the place across and down that comes next; the button comes up
 * once none are left. */
static const i16 *mouse_script;
static int mouse_looks_left;

__attribute__((weak)) void MSGetMousePos(MSWin *window, int *x, int *y)
{
    note_call(MOUSE_POSITION, window);
    if (mouse_script != 0) {
        *x = mouse_script[0];
        *y = mouse_script[1];
        mouse_script += 2;
        mouse_looks_left--;
        return;
    }
    *x = given.pair[0];
    *y = given.pair[1];
}

__attribute__((weak)) int wait_mouse_button(MSWin *window, char left, char remove, char wait)
{
    struct noted_call *note = note_call(WAIT_MOUSE_BUTTON, window);

    note->numbers[0] = (signed char)left;
    note->numbers[1] = (signed char)remove;
    note->numbers[2] = (signed char)wait;
    if (mouse_script != 0)
        return mouse_looks_left == 0;
    return (i16)given.system_answer;
}

__attribute__((weak)) void scroll_get_range_ex_1070_604d(MSWin *window, int *least,
                                                         int *greatest, int flag)
{
    note_call(SCROLL_RANGE, window)->numbers[0] = flag;
    *least = given.pair[0];
    *greatest = given.pair[1];
}

/* A text is as long as the case's answer and this much more for each of its letters. */
static int width_of_a_letter;

static int letters_of(const char *text)
{
    int count = 0;

    while (text[count] != 0)
        count++;
    return count;
}

__attribute__((weak)) int MSGetTextLength(unsigned handle, const char *text)
{
    struct noted_call *note = note_call(TEXT_LENGTH, 0);

    note->numbers[0] = handle;
    note_text(note, text);
    return (i16)(given.system_answer + width_of_a_letter * letters_of(text));
}

__attribute__((weak)) int MSGetLineHeight(unsigned handle)
{
    note_call(LINE_HEIGHT, 0)->numbers[0] = handle;
    return (i16)given.system_answer;
}

__attribute__((weak)) void MSGetDesktopSize(void *area)
{
    RECT *desktop = area;

    note_call(DESKTOP_SIZE, 0);
    desktop->left = given.desktop[0];
    desktop->top = given.desktop[1];
    desktop->right = given.desktop[2];
    desktop->bottom = given.desktop[3];
}

static int read_system_case(void)
{
    int item;

    if (!read_exactly(&given, sizeof given))
        return 0;
    fill_with_pattern(&window_object, sizeof window_object, 35);
    window_object.win = (void *)given.window;
    window_object.disabled = given.disabled;
    fill_with_pattern(&control, sizeof control, 36);
    control.hwnd = given.handle;
    fill_with_pattern(&button, sizeof button, 37);
    button.hwnd = given.handle;
    button.enabled = given.enabled;
    menu.hmenu = given.handle;
    font.hfont = given.handle;
    g_menu_owner.hmenu = given.handle;
    fill_with_pattern(&popup, sizeof popup, 38);
    popup.font = &font;
    popup.pad_y = given.numbers[0];
    popup.gap_x = given.numbers[1];
    list.count = given.list_count;
    list.items = listed;
    for (item = 0; item < LISTED_WINDOWS; item++)
        listed[item].hwnd = FIRST_LISTED_WINDOW + item;
    given_area.left = given.edges[0];
    given_area.top = given.edges[1];
    given_area.right = given.edges[2];
    given_area.bottom = given.edges[3];
    fill_with_pattern(&game_window, sizeof game_window, 39);
    ((GRPort *)game_window.port)->win = (void *)given.long_number;
    give_size(&((GRPort *)game_window.port)->bounds);
    ((DialogWin *)game_window.dialog)->win = (void *)given.window;
    ((DialogWin *)game_window.dialog)->disabled = given.disabled;
    ticks_to_report = (long)given.system_answer;
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    return 1;
}

/* answer: what the routine gives (32-bit; nought where it gives nothing), the two numbers
 *         it gives through pointers (16-bit each; nought where it gives none), the window
 *         object's window (32-bit) and whether it takes no input (one byte) afterwards,
 *         whether the button can be pressed afterwards (16-bit), how many calls on the
 *         system were made (one byte), then the first NOTED_CALLS of them */
static void write_system_answer_with_pair(long result, int first, int second)
{
    i32 result_given = (i32)result;
    far_ref window = (far_ref)window_object.win;

    write_exactly(&result_given, sizeof result_given);
    write_i16(first);
    write_i16(second);
    write_exactly(&window, sizeof window);
    write_exactly(&window_object.disabled, 1);
    write_i16(button.enabled);
    write_exactly(&calls_made, 1);
    write_exactly(noted, sizeof noted);
}

static void write_system_answer(long result)
{
    write_system_answer_with_pair(result, 0, 0);
}

#define GIVING_NOTHING_RUNNER(routine, ...) \
    static void run_##routine##_cases(void) \
    { \
        while (read_system_case()) { \
            routine(__VA_ARGS__); \
            write_system_answer(0); \
        } \
    }
#define GIVING_NUMBER_RUNNER(routine, ...) \
    static void run_##routine##_cases(void) \
    { \
        while (read_system_case()) \
            write_system_answer(routine(__VA_ARGS__)); \
    }
#define WINDOW_PAIR_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_system_case()) { \
            int first = 0, second = 0; \
            routine((void *)&window_object, &first, &second); \
            write_system_answer_with_pair(0, first, second); \
        } \
    }

/* An area a routine gives through a pointer travels as the answer's numbers: right and
 * bottom in the high and low halves of what the routine gives, left and top as the pair. */
#define WINDOW_GIVING_AREA_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_system_case()) { \
            RECT area = { 0, 0, 0, 0 }; \
            routine((void *)&window_object, &area); \
            write_system_answer_with_pair( \
                (long)(((far_ref)(u16)area.right << 16) | (u16)area.bottom), area.left, \
                area.top); \
        } \
    }

#define THE_WINDOW (void *)&window_object
#define WINDOW_TWO_NUMBERS_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, THE_WINDOW, given.numbers[0], given.numbers[1])
#define MENU_TEXT_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, &menu, (long)given.long_number, given.title)
#define CONTROL_TWO_NUMBERS_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, &control, given.numbers[0], given.numbers[1])
#define CONTROL_PLACE_RUNNER(routine) CONTROL_TWO_NUMBERS_RUNNER(routine)
/* What the routine gives is the menu's handle afterwards. */
#define MENU_INIT_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_system_case()) { \
            routine(&menu, given.numbers[0]); \
            write_system_answer(menu.hmenu); \
        } \
    }
/* The pair the routine gives is the pointer object's handle and number afterwards. */
#define CURSOR_LOAD_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        static CursorClass cursor; \
\
        while (read_system_case()) { \
            fill_with_pattern(&cursor, sizeof cursor, 56); \
            routine(&cursor, given.numbers[0]); \
            write_system_answer_with_pair(0, (i16)cursor.hcursor, cursor.id); \
        } \
    }
#define MENU_INSERT_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, &menu, given.numbers[0], given.numbers[1], given.title, \
                          given.long_number)
#define MENU_INSERT_NEXT_ID_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, &menu, given.numbers[0], given.numbers[1], given.title)
#define TRACK_FIRST_SUBMENU_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, THE_WINDOW, &menu, given.numbers[0], given.numbers[1])
#define TRACK_SUBMENU_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, THE_WINDOW, &menu, given.numbers[0], given.numbers[1], \
                          given.numbers[2])
#define CONTROL_PAIR_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_system_case()) { \
            int first = 0, second = 0; \
            routine(&control, &first, &second); \
            write_system_answer_with_pair(0, first, second); \
        } \
    }
/* As a system case, for an event window whose window is the case's and whose menu is the
 * case's 32-bit number. */
#define EVENT_WINDOW_WITH_MENU_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        static EventWin event_window; \
\
        while (read_system_case()) { \
            fill_with_pattern(&event_window, sizeof event_window, 55); \
            event_window.win = (void *)given.window; \
            event_window.menu = (void *)given.long_number; \
            routine(&event_window); \
            write_system_answer(0); \
        } \
    }
/* As a system case, for a pointer object whose handle is the case's first number. */
#define WINDOW_CURSOR_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        static CursorClass cursor; \
\
        while (read_system_case()) { \
            fill_with_pattern(&cursor, sizeof cursor, 54); \
            cursor.hcursor = given.numbers[0]; \
            routine(THE_WINDOW, &cursor); \
            write_system_answer(0); \
        } \
    }
/* As a system case, for a pointer object whose handle is the case's first number, shown
 * at once or not as the case's second number says. */
#define WINDOW_CURSOR_NOW_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        static CursorClass cursor; \
\
        while (read_system_case()) { \
            fill_with_pattern(&cursor, sizeof cursor, 62); \
            cursor.hcursor = given.numbers[0]; \
            routine(THE_WINDOW, (void *)&cursor, given.numbers[1]); \
            write_system_answer(0); \
        } \
    }
/* As a system case, for a set of colours whose palette is the case's first number. */
#define WINDOW_PALETTE_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        static CTable colors; \
\
        while (read_system_case()) { \
            fill_with_pattern(&colors, sizeof colors, 63); \
            colors.hpal = (u16)given.numbers[0]; \
            routine(THE_WINDOW, &colors); \
            write_system_answer(0); \
        } \
    }
#define CONTROL_NUMBER_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, (void *)&control, given.numbers[0])
/* As a system case, for a scroll bar whose handle is the case's handle; what the routine
 * gives is the place the bar's thumb shows afterwards. */
#define SCROLL_BAR_PLACE_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        static SScrollBar bar; \
\
        while (read_system_case()) { \
            fill_with_pattern(&bar, sizeof bar, 52); \
            bar.hwnd = given.handle; \
            routine(&bar, given.numbers[0]); \
            write_system_answer(bar.pos); \
        } \
    }
/* As a system case, for a window object whose window is the case's window and the menu
 * whose handle is the case's handle; what the routine gives is where the window's menu
 * object is afterwards, MENU_OBJECT_MARK for the menu handed over. */
#define MENU_OBJECT_MARK 0x4d4e5500
#define EVENT_WINDOW_MENU_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        static EventWin event_window; \
\
        while (read_system_case()) { \
            fill_with_pattern(&event_window, sizeof event_window, 53); \
            event_window.win = (void *)given.window; \
            routine(&event_window, &menu); \
            write_system_answer(event_window.menu == (void *)&menu \
                                    ? MENU_OBJECT_MARK \
                                    : (int)(far_ref)event_window.menu); \
        } \
    }
#define GAME_WINDOW_RUNNER(routine) GIVING_NOTHING_RUNNER(routine, &game_window)
#define GAME_WINDOW_AREA_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, &game_window, given.has_area ? &given_area : 0)
/* A dialog window with a chain of controls.
 * case:   the window object's window (32-bit) and whether it takes no input (one byte);
 *         whether the keys move between its controls (one byte); which of the
 *         CHAINED_CONTROLS controls is its first, which comes after each, and for each
 *         whether it takes the keyboard when the window opens (one byte each; -1 for no
 *         control). Control k's handle in the system is FIRST_CHAINED_HANDLE + k.
 * answer: as for a system case; a call that gives the keyboard to a control is noted with
 *         the window object's window and which control it was given */
#define CHAINED_CONTROLS 3
#define FIRST_CHAINED_HANDLE 0x2a0

struct focus_case {
    far_ref window;
    signed char disabled;
    signed char keyboard_nav;
    signed char first;
    signed char next[CHAINED_CONTROLS];
    signed char initial_focus[CHAINED_CONTROLS];
} __attribute__((packed));

static DlgControl chained[CHAINED_CONTROLS];

static DlgControl *chained_control(int which)
{
    return which < 0 ? 0 : &chained[which];
}

/* Gives the object whose controls a focus given is noted by, as their distance into it,
 * where they are not those of the chain of the focus cases. */
static char *(*focus_object)(void);
/* Set where a focus given is noted by the control's id and kind instead. */
static int focus_noted_by_id;

__attribute__((weak)) void focus_at_or_after(void *window, void *control)
{
    struct noted_call *note = note_call(FOCUS_AT_OR_AFTER, ((DialogWin *)window)->win);

    if (focus_noted_by_id) {
        note->numbers[0] = ((DlgControl *)control)->id;
        note->numbers[1] = ((DlgControl *)control)->kind;
    } else if (focus_object != 0)
        note->numbers[0] = (i16)((char *)control - focus_object());
    else
        note->numbers[0] = (DlgControl *)control - chained;
}

static int read_focus_case(void)
{
    struct focus_case focus;
    int which;

    if (!read_exactly(&focus, sizeof focus))
        return 0;
    fill_with_pattern(&window_object, sizeof window_object, 40);
    window_object.win = (void *)focus.window;
    window_object.disabled = focus.disabled;
    window_object.keyboard_nav = focus.keyboard_nav;
    window_object.first_ctl = chained_control(focus.first);
    for (which = 0; which < CHAINED_CONTROLS; which++) {
        fill_with_pattern(&chained[which], sizeof chained[which], 41 + which);
        chained[which].next = chained_control(focus.next[which]);
        chained[which].initial_focus = focus.initial_focus[which];
        chained[which].hwnd = FIRST_CHAINED_HANDLE + which;
    }
    __builtin_memset(&button, 0, sizeof button);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    return 1;
}

#define FOCUS_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_focus_case()) { \
            routine(THE_WINDOW); \
            write_system_answer(0); \
        } \
    }
/* For a routine given a game window: the dialog window with its chain is the game
 * window's own, and is put back where the answer is written from. */
#define GAME_WINDOW_FOCUS_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_focus_case()) { \
            *(DialogWin *)game_window.dialog = window_object; \
            routine(&game_window); \
            window_object = *(DialogWin *)game_window.dialog; \
            write_system_answer(0); \
        } \
    }
/* The map window, a child window, with the routines it names to be called back.
 * case:   the window object's window and the surface of its drawing port (32-bit each);
 *         whether it names a routine for laying itself out, for painting itself and for a
 *         change of its size (one byte each); the two numbers a routine is given (16-bit
 *         each); how far the map is zoomed (16-bit); the four edges of its port's bounds
 *         (16-bit each). The two numbers are also the column and row the cursor is on,
 *         and the first two edges the first column and row the map window shows.
 * answer: what the routine gives, nought where it gives nothing, how far the map is
 *         zoomed and the column and row the map is centred on afterwards (16-bit each);
 *         how far into the window object the window whose event is being handled is, or
 *         nought for none (32-bit); how many calls were made (one byte), then the first
 *         NOTED_CALLS of them. A routine called back is noted with which of the three it
 *         is, and the number it was given if it is given one. */
struct handler_case {
    far_ref window;
    far_ref surface;
    unsigned char has_relayout;
    unsigned char has_repaint;
    unsigned char has_resize;
    i16 number;
    i16 second_number;
    i16 zoom;
    i16 bounds[4];
} __attribute__((packed));

/* Wider than any count of squares a case reaches, so that the C port's own limit on the
 * square MapWin_WinPos2MapPos gives (its PORT: edit) never applies. */
#define VIEW_WITHOUT_LIMIT 0x10000
__attribute__((weak)) int g_view_w;
__attribute__((weak)) int g_view_h;

enum { RELAYOUT_HANDLER = 1, REPAINT_HANDLER, RESIZE_HANDLER };

/* The game's own map window, which the routines given no window work on. */
__attribute__((weak)) MapWin g_map_window;
#define map_window g_map_window
#define child_window (*(ColChild *)map_window.colchild)
static struct handler_case handler_given;

static void lay_out_again(void) { note_call(HANDLER_CALLED, 0)->numbers[0] = RELAYOUT_HANDLER; }
static void paint_again(void) { note_call(HANDLER_CALLED, 0)->numbers[0] = REPAINT_HANDLER; }
static void take_new_size(int size_code)
{
    struct noted_call *note = note_call(HANDLER_CALLED, 0);

    note->numbers[0] = RESIZE_HANDLER;
    note->numbers[1] = size_code;
}

#define THE_CHILD_AS_GAME_WINDOW ((GameWin *)child_window.gamewin)

static int read_handler_case(void)
{
    GRPort *port = (GRPort *)THE_CHILD_AS_GAME_WINDOW->port;
    DialogWin *dialog = (DialogWin *)THE_CHILD_AS_GAME_WINDOW->dialog;

    if (!read_exactly(&handler_given, sizeof handler_given))
        return 0;
    fill_with_pattern(&map_window, sizeof map_window, 44);
    map_window.zoom = handler_given.zoom;
    g_map_center_x = 0;
    g_map_center_y = 0;
    g_cursor_x = handler_given.number;
    g_cursor_y = handler_given.second_number;
    g_view_x0 = handler_given.bounds[0];
    g_view_y0 = handler_given.bounds[1];
    g_view_w = VIEW_WITHOUT_LIMIT;
    g_view_h = VIEW_WITHOUT_LIMIT;
    port->win = (void *)handler_given.surface;
    port->bounds.left = handler_given.bounds[0];
    port->bounds.top = handler_given.bounds[1];
    port->bounds.right = handler_given.bounds[2];
    port->bounds.bottom = handler_given.bounds[3];
    dialog->win = (void *)handler_given.window;
    THE_CHILD_AS_GAME_WINDOW->relayout = handler_given.has_relayout ? (void *)lay_out_again : 0;
    child_window.repaint = handler_given.has_repaint ? (void *)paint_again : 0;
    child_window.resize = handler_given.has_resize ? (void *)take_new_size : 0;
    g_current_window = 0;
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    return 1;
}

static void write_handler_answer(int result)
{
    i32 place_in_the_object =
        g_current_window == 0 ? 0 : (i32)((char *)g_current_window - (char *)&map_window);

    write_i16(result);
    write_i16(map_window.zoom);
    write_i16(g_map_center_x);
    write_i16(g_map_center_y);
    write_exactly(&place_in_the_object, sizeof place_in_the_object);
    write_exactly(&calls_made, 1);
    write_exactly(noted, sizeof noted);
}

#define HANDLER_RUNNER(routine, ...) \
    static void run_##routine##_cases(void) \
    { \
        while (read_handler_case()) { \
            routine(__VA_ARGS__); \
            write_handler_answer(0); \
        } \
    }
#define ZOOM_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_handler_case()) \
            write_handler_answer(routine(&map_window)); \
    }
HANDLER_RUNNER(MapWin_Recenter, &map_window, handler_given.number, handler_given.second_number)
ZOOM_RUNNER(MapWin_ZoomIn)
HANDLER_RUNNER(MapWin_Reposition, &map_window, handler_given.number, handler_given.second_number)
HANDLER_RUNNER(MapWin_ShowMap_all, &map_window)
HANDLER_RUNNER(recenter_map_on_cursor)
HANDLER_RUNNER(ShowMap)
ZOOM_RUNNER(MapWin_ZoomOut)
HANDLER_RUNNER(call_relayout_handler, THE_CHILD_AS_GAME_WINDOW)
HANDLER_RUNNER(call_repaint_handler, &child_window)
HANDLER_RUNNER(call_handler_slot_1894, &child_window, handler_given.number)
HANDLER_RUNNER(GameWin_Redraw, THE_CHILD_AS_GAME_WINDOW)

/* The mouse on the map window: the map window, its event handled, with the dialog window
 * and chain of controls of a focus case. The game's pointers have handles
 * FIRST_POINTER_HANDLE onwards.
 * case:   a focus case; then the point; the four edges of the map's area; how far the map
 *         is zoomed; the first column and row it shows; the view mode; the selected unit
 *         (16-bit each); the selected unit's column and row (one byte each); the handle of
 *         the game's menus; what the system answers for the left button being down; the
 *         window's drag and whether its left button is held; which pointer the map shows;
 *         whether the left button was pressed on the selected unit (16-bit each); whether
 *         a right click and a press of the left button are being handled, and whether an
 *         event is being handled (one byte each).
 * answer: as for a system case; then whether a right click and a press of the left button
 *         are being handled, the window's drag and whether its left button is held, which
 *         pointer the map shows and whether the left button was pressed on the selected
 *         unit (16-bit each). */
#define FIRST_POINTER_HANDLE 0x3c0
__attribute__((weak)) CursorClass g_cursors[0xf];
struct map_mouse_case {
    i16 point[2];
    i16 area[4];
    i16 zoom;
    i16 first_square[2];
    i16 view_mode;
    i16 selected_unit;
    unsigned char unit_square[2];
    i16 menu_handle;
    i16 button_down;
    i16 drag;
    i16 lbutton_held;
    i16 cursor_state;
    i16 press_on_unit;
    unsigned char busy;
    unsigned char event_handled;
} __attribute__((packed));

static struct map_mouse_case mouse;

static int read_map_mouse_case(void)
{
    DialogWin *dialog = (DialogWin *)THE_CHILD_AS_GAME_WINDOW->dialog;
    int pointer;

    if (!read_focus_case() || !read_exactly(&mouse, sizeof mouse))
        return 0;
    fill_with_pattern(&map_window, sizeof map_window, 44);
    *dialog = window_object;
    map_window.zoom = mouse.zoom;
    map_window.drag = mouse.drag;
    map_window.lbutton_held = mouse.lbutton_held;
    child_window.rect.left = mouse.area[0];
    child_window.rect.top = mouse.area[1];
    child_window.rect.right = mouse.area[2];
    child_window.rect.bottom = mouse.area[3];
    g_view_x0 = mouse.first_square[0];
    g_view_y0 = mouse.first_square[1];
    g_view_w = VIEW_WITHOUT_LIMIT;
    g_view_h = VIEW_WITHOUT_LIMIT;
    g_game.view_mode = mouse.view_mode;
    g_game.selected_unit = mouse.selected_unit;
    g_units[mouse.selected_unit].x = mouse.unit_square[0];
    g_units[mouse.selected_unit].y = mouse.unit_square[1];
    g_menu_owner.hmenu = mouse.menu_handle;
    given.system_answer = mouse.button_down;
    g_cursor_state = mouse.cursor_state;
    g_press_on_unit = mouse.press_on_unit;
    for (pointer = 0; pointer < (int)(sizeof g_cursors / sizeof g_cursors[0]); pointer++)
        ((i16 *)&g_cursors[pointer])[0] = FIRST_POINTER_HANDLE + pointer;
    g_map_click_busy = mouse.busy;
    g_map_ldown_busy = mouse.busy;
    g_current_window = mouse.event_handled ? dialog : 0;
    return 1;
}

static void write_map_mouse_answer(void)
{
    g_current_window = 0;
    window_object = *(DialogWin *)THE_CHILD_AS_GAME_WINDOW->dialog;
    write_system_answer(0);
    write_i16(g_map_click_busy);
    write_i16(g_map_ldown_busy);
    write_i16(map_window.drag);
    write_i16(map_window.lbutton_held);
    write_i16(g_cursor_state);
    write_i16(g_press_on_unit);
}

#define MAP_MOUSE_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_map_mouse_case()) { \
            routine(mouse.point[0], mouse.point[1]); \
            write_map_mouse_answer(); \
        } \
    }
MAP_MOUSE_RUNNER(MapWin_RightMouseClick)
MAP_MOUSE_RUNNER(MapWin_LeftMouseDown)
MAP_MOUSE_RUNNER(MapWin_TrackMouse)

/* The two calls on Windows that MapWin_ShowMap makes, which only work on the area they
 * are given, as Windows does them. */
__attribute__((weak)) void SetRect(RECT *area, int left, int top, int right, int bottom)
{
    area->left = left;
    area->top = top;
    area->right = right;
    area->bottom = bottom;
}

__attribute__((weak)) void OffsetRect(RECT *area, int across, int down)
{
    area->left += across;
    area->right += across;
    area->top += down;
    area->bottom += down;
}

/* As a handler case, with the case's zoom asked for of a map window zoomed as far as the
 * case's first number. */
static void run_MapWin_SetZoom_cases(void)
{
    while (read_handler_case()) {
        map_window.zoom = handler_given.number;
        MapWin_SetZoom(&map_window, handler_given.zoom);
        write_handler_answer(0);
    }
}

/* A click on the mini window, which is the window whose event is being handled and has one
 * control, the first of the chain, that takes the keyboard when the window opens.
 * case:   a handler case for the map window, its two numbers being where the click was;
 *         then the mini window's window (32-bit), the four edges of the area its small
 *         map is drawn in, how far the small map starts from that area's corner, across
 *         and down, and the width and height of its squares (16-bit each)
 * answer: as for a handler case; while the window whose event is being handled is still
 *         the mini window, its place in the object is MINI_WINDOW_MARK */
#define MINI_WINDOW_MARK 0x4d49
#define MINI_CLICK_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        static MiniWin mini_window; \
        DialogWin *mini_dialog = (DialogWin *)((char *)&mini_window + PORT_DIALOG_BASE); \
        struct { \
            far_ref window; \
            i16 map_area[4]; \
            i16 origin[2]; \
            i16 square[2]; \
        } __attribute__((packed)) mini_given; \
\
        while (read_handler_case() && read_exactly(&mini_given, sizeof mini_given)) { \
            fill_with_pattern(&mini_window, sizeof mini_window, 46); \
            fill_with_pattern(&chained[0], sizeof chained[0], 41); \
            chained[0].next = 0; \
            chained[0].initial_focus = 1; \
            mini_dialog->win = (void *)mini_given.window; \
            mini_dialog->disabled = 0; \
            mini_dialog->keyboard_nav = 1; \
            mini_dialog->first_ctl = &chained[0]; \
            mini_window.clip.left = mini_given.map_area[0]; \
            mini_window.clip.top = mini_given.map_area[1]; \
            mini_window.clip.right = mini_given.map_area[2]; \
            mini_window.clip.bottom = mini_given.map_area[3]; \
            g_view_org_x = mini_given.origin[0]; \
            g_view_org_y = mini_given.origin[1]; \
            g_view_tile_w = mini_given.square[0]; \
            g_view_tile_h = mini_given.square[1]; \
            g_current_window = mini_dialog; \
            routine(handler_given.number, handler_given.second_number); \
            if (g_current_window == (void *)mini_dialog) \
                g_current_window = (char *)&map_window + MINI_WINDOW_MARK; \
            write_handler_answer(0); \
        } \
    }
MINI_CLICK_RUNNER(MiniWin_LeftMouseClick)
MINI_CLICK_RUNNER(MiniWin_RightMouseClick)

/* Before each case both pages hold PAGE_BEFORE.
 * case:   the window object's window (32-bit); the least and the greatest place the system
 *         gives for a scroll bar, and the page asked for (16-bit each)
 * answer: the window's horizontal and vertical pages afterwards (16-bit each), how many
 *         calls were made on the system (one byte) and the calls, as for a system case */
#define PAGE_BEFORE 0x5a5a
#define PAGE_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        static EventWin paged_window; \
        struct { \
            far_ref window; \
            i16 range[2]; \
            i16 page; \
        } __attribute__((packed)) page_given; \
\
        while (read_exactly(&page_given, sizeof page_given)) { \
            fill_with_pattern(&paged_window, sizeof paged_window, 45); \
            paged_window.win = (void *)page_given.window; \
            paged_window.hpage = PAGE_BEFORE; \
            paged_window.vpage = PAGE_BEFORE; \
            given.pair[0] = page_given.range[0]; \
            given.pair[1] = page_given.range[1]; \
            __builtin_memset(noted, 0, sizeof noted); \
            calls_made = 0; \
            routine(&paged_window, page_given.page); \
            write_i16(paged_window.hpage); \
            write_i16(paged_window.vpage); \
            write_exactly(&calls_made, 1); \
            write_exactly(noted, sizeof noted); \
        } \
    }
PAGE_RUNNER(set_hpage)
PAGE_RUNNER(set_vpage)

extern void set_bar_page(SScrollBar *bar, int page);

/* Before each case the bar's page holds PAGE_BEFORE.
 * case:   the handle of the bar's own window; the least and the greatest place the system
 *         gives for a scroll bar, and the page asked for (16-bit each)
 * answer: the bar's page and the place of its thumb afterwards (16-bit each), how many
 *         calls were made on the system (one byte) and the calls, as for a system case */
#define BAR_PLACE_BEFORE 0x1234
static void run_set_bar_page_cases(void)
{
    static SScrollBar bar;
    struct {
        i16 handle;
        i16 range[2];
        i16 page;
    } __attribute__((packed)) bar_given;

    while (read_exactly(&bar_given, sizeof bar_given)) {
        fill_with_pattern(&bar, sizeof bar, 61);
        bar.hwnd = bar_given.handle;
        bar.page = PAGE_BEFORE;
        bar.pos = BAR_PLACE_BEFORE;
        given.pair[0] = bar_given.range[0];
        given.pair[1] = bar_given.range[1];
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        set_bar_page(&bar, bar_given.page);
        write_i16(bar.page);
        write_i16(bar.pos);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* A screen as it closes. The headers this file reads do not lay the two screens out, so
 * the screen is SCREEN_OBJECT_BYTES bytes, more than either takes, that hold
 * UNTOUCHED_BYTE wherever its window is not, and the answer says what the routine changed
 * in them.
 * case:   the window of the main window and of the screen that closes (32-bit each);
 *         whether Europe's screen is open (16-bit)
 * answer: how many bytes of the screen changed, the number the first two of them hold
 *         afterwards, and whether Europe's screen is open afterwards (16-bit each); how
 *         many calls were made on the system (one byte) and the calls, as for a system
 *         case */
#define SCREEN_OBJECT_BYTES 0x8000
#define UNTOUCHED_BYTE 0x5a
struct closing_case {
    far_ref main_window;
    far_ref window;
    i16 europe_open;
} __attribute__((packed));

static void run_closing_cases(void (*close_screen)(void *screen))
{
    static char screen[SCREEN_OBJECT_BYTES];
    static char screen_before[SCREEN_OBJECT_BYTES];
    struct closing_case closing_given;
    i16 changed_number;
    int changed_bytes;
    int position;

    while (read_exactly(&closing_given, sizeof closing_given)) {
        fill_with_pattern(&g_main_win, sizeof g_main_win, 47);
        ((Screen *)&g_main_win)->win = (void *)closing_given.main_window;
        g_europe_screen_open = closing_given.europe_open;
        __builtin_memset(screen, UNTOUCHED_BYTE, sizeof screen);
        ((DialogWin *)(screen + PORT_DIALOG_BASE))->win = (void *)closing_given.window;
        __builtin_memcpy(screen_before, screen, sizeof screen);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        close_screen(screen);
        changed_bytes = 0;
        changed_number = 0;
        for (position = sizeof screen - 1; position >= 0; position--) {
            if (screen[position] == screen_before[position])
                continue;
            changed_bytes++;
            __builtin_memcpy(&changed_number, screen + position, sizeof changed_number);
        }
        write_i16(changed_bytes);
        write_i16(changed_number);
        write_i16(g_europe_screen_open);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

static void close_europe(void *screen) { EuropeWin_Done(screen); }
static void close_colony(void *screen) { ColonyWin_Done(screen); }
static void run_EuropeWin_Done_cases(void) { run_closing_cases(close_europe); }
static void run_ColonyWin_Done_cases(void) { run_closing_cases(close_colony); }

/* case:   the window object's window (32-bit); the least width and height and the greatest
 *         width and height the window may be dragged to, and the width and height asked
 *         for (16-bit each)
 * answer: how many calls were made on the system (one byte) and the calls */
static void run_win_clamp_client_size_cases(void)
{
    static char game_window_bytes[SCREEN_OBJECT_BYTES];
    struct {
        far_ref window;
        i16 least[2];
        i16 greatest[2];
        i16 asked[2];
    } __attribute__((packed)) clamp_given;
    EventWin *event_window = (EventWin *)(game_window_bytes + PORT_DIALOG_BASE);

    while (read_exactly(&clamp_given, sizeof clamp_given)) {
        __builtin_memset(game_window_bytes, UNTOUCHED_BYTE, sizeof game_window_bytes);
        event_window->win = (void *)clamp_given.window;
        event_window->min_track_w = clamp_given.least[0];
        event_window->min_track_h = clamp_given.least[1];
        event_window->max_track_w = clamp_given.greatest[0];
        event_window->max_track_h = clamp_given.greatest[1];
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        win_clamp_client_size((void *)game_window_bytes, clamp_given.asked[0],
                              clamp_given.asked[1]);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

__attribute__((weak)) GamePrefs g_prefs_root;

extern void ColChild_MinButton(void);
extern void ColChild_OnMove(void);
extern void MainWin_OnMove(void);
extern void MainWin_OnSize(void);
extern void GamePrefs_Default(GamePrefs *prefs);

#define MOST_PLACEMENTS 32
#define PLACED_WINDOWS 3
#define PREFS_SALT 71
#define UNPLACED_WINDOW 0x7000

/* A window's event is handled with the preferences holding their pattern. The first
 * PLACED_WINDOWS placements are for the case's windows, each next for UNPLACED_WINDOW and
 * its place. A child window is given one control, which is its first.
 * case:   the window object's window (32-bit); how many placements are in use and the
 *         windows of the first PLACED_WINDOWS (16-bit each); the number the child window's
 *         placement is kept under (16-bit), whether it is kept and whether the keys move
 *         between the window's controls (one byte each); what the system answers for the
 *         window being an icon and being maximized (16-bit each); the four edges of the
 *         desktop and of the window's parent, and the four of the window (16-bit each)
 * answer: the preferences' bytes afterwards, how many calls were made on the system (one
 *         byte) and the calls */
static void run_placement_cases(void (*handle_event)(void), int is_child)
{
    static char child_bytes[SCREEN_OBJECT_BYTES];
    struct {
        far_ref window;
        i16 count;
        i16 placed[PLACED_WINDOWS];
        i16 kept_under;
        signed char is_kept;
        signed char keyboard_nav;
        i16 minimized;
        i16 maximized;
        i16 desktop[4];
        i16 window_size[4];
    } __attribute__((packed)) placed_given;
    ColChild *child = (ColChild *)child_bytes;
    DialogWin *dialog = (DialogWin *)(child_bytes + PORT_DIALOG_BASE);
    int entry;

    while (read_exactly(&placed_given, sizeof placed_given)) {
        fill_with_pattern(&g_prefs_root, sizeof g_prefs_root, PREFS_SALT);
        g_prefs_root.count = placed_given.count;
        for (entry = 0; entry < MOST_PLACEMENTS; entry++)
            g_prefs_root.windows[entry].id =
                entry < PLACED_WINDOWS ? placed_given.placed[entry] : UNPLACED_WINDOW + entry;
        __builtin_memset(child_bytes, UNTOUCHED_BYTE, sizeof child_bytes);
        fill_with_pattern(&chained[0], sizeof chained[0], 72);
        chained[0].next = 0;
        chained[0].initial_focus = 0;
        dialog->win = (void *)placed_given.window;
        dialog->keyboard_nav = placed_given.keyboard_nav;
        dialog->first_ctl = &chained[0];
        child->which = placed_given.kept_under;
        child->save_flag = placed_given.is_kept;
        window_object.win = (void *)placed_given.window;
        g_current_window = is_child ? (void *)dialog : (void *)&window_object;
        given.system_answer = (far_ref)(i32)placed_given.minimized;
        maximized_differs = 1;
        maximized_answer = placed_given.maximized;
        window_size_differs = 1;
        __builtin_memcpy(given.desktop, placed_given.desktop, sizeof given.desktop);
        __builtin_memcpy(window_size_answer, placed_given.window_size, sizeof window_size_answer);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        handle_event();
        maximized_differs = 0;
        window_size_differs = 0;
        g_current_window = 0;
        write_exactly(&g_prefs_root, sizeof g_prefs_root);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}
static void run_ColChild_MinButton_cases(void) { run_placement_cases(ColChild_MinButton, 1); }
static void run_ColChild_OnMove_cases(void) { run_placement_cases(ColChild_OnMove, 1); }
static void run_MainWin_OnMove_cases(void) { run_placement_cases(MainWin_OnMove, 0); }
static void run_MainWin_OnSize_cases(void) { run_placement_cases(MainWin_OnSize, 0); }

/* Before each case the preferences hold their pattern.
 * case:   the four edges of the desktop (16-bit each)
 * answer: the preferences' bytes afterwards, how many calls were made on the system (one
 *         byte) and the calls */
extern void answer_file_calls_with(i32 answer);
extern void write_file_calls_noted(void);

/* Before each case the preferences hold their pattern. The calls on files are the files
 * group's stand-ins, which fill what is read with bytes counting up from 0xa0.
 * case:   what the system answers each call on files (32-bit); the four edges of the
 *         desktop (16-bit each)
 * answer: the preferences' bytes afterwards; the calls on files as the files group notes
 *         them; how many other calls were made on the system (one byte) and the calls */
static void run_prefs_load_cases(void (*load)(GamePrefs *prefs))
{
    static GamePrefs prefs;
    struct {
        i32 file_answer;
        i16 desktop[4];
    } __attribute__((packed)) load_given;

    while (read_exactly(&load_given, sizeof load_given)) {
        fill_with_pattern(&prefs, sizeof prefs, PREFS_SALT);
        __builtin_memcpy(given.desktop, load_given.desktop, sizeof given.desktop);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        answer_file_calls_with(load_given.file_answer);
        load(&prefs);
        write_exactly(&prefs, sizeof prefs);
        write_file_calls_noted();
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* As for GamePrefs_LoadPrefs; the desktop is not asked for. */
static void run_prefs_save_cases(void (*save)(GamePrefs *prefs))
{
    static GamePrefs prefs;
    struct {
        i32 file_answer;
        i16 desktop[4];
    } __attribute__((packed)) save_given;

    while (read_exactly(&save_given, sizeof save_given)) {
        fill_with_pattern(&prefs, sizeof prefs, PREFS_SALT);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        answer_file_calls_with(save_given.file_answer);
        save(&prefs);
        write_exactly(&prefs, sizeof prefs);
        write_file_calls_noted();
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* The preferences are loaded when they are made and saved when they are let go of. */
extern void make_prefs(GamePrefs *prefs) __asm__("_ZN9GamePrefsC1Ev");
extern void unmake_prefs(GamePrefs *prefs) __asm__("_ZN9GamePrefsD1Ev");

static void run_GamePrefs_LoadPrefs_cases(void) { run_prefs_load_cases(GamePrefs_LoadPrefs); }
static void run_GamePrefs_ctor_cases(void) { run_prefs_load_cases(make_prefs); }
static void run_GamePrefs_SavePrefs_cases(void) { run_prefs_save_cases(GamePrefs_SavePrefs); }
static void run_GamePrefs_dtor_cases(void) { run_prefs_save_cases(unmake_prefs); }

static void run_GamePrefs_Default_cases(void)
{
    static GamePrefs prefs;
    i16 desktop[4];

    while (read_exactly(desktop, sizeof desktop)) {
        fill_with_pattern(&prefs, sizeof prefs, PREFS_SALT);
        __builtin_memcpy(given.desktop, desktop, sizeof given.desktop);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        GamePrefs_Default(&prefs);
        write_exactly(&prefs, sizeof prefs);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

extern void ColChild_ExtractSprite(ColChild *child);

/* case:   nothing is read of it (one byte)
 * answer: the width and height of the child window's pictures afterwards, and how many
 *         bytes of the child window changed (16-bit each) */
static void run_ColChild_ExtractSprite_cases(void)
{
    static char child_bytes[SCREEN_OBJECT_BYTES];
    ColChild *child = (ColChild *)child_bytes;
    char unread;
    int position;
    int changed;

    while (read_exactly(&unread, 1)) {
        __builtin_memset(child_bytes, UNTOUCHED_BYTE, sizeof child_bytes);
        ColChild_ExtractSprite(child);
        changed = 0;
        for (position = 0; position < (int)sizeof child_bytes; position++)
            changed += child_bytes[position] != UNTOUCHED_BYTE;
        write_i16(child->tile_w);
        write_i16(child->tile_h);
        write_i16(changed);
    }
}

#define ORDER_COUNT 17
__attribute__((weak)) unsigned char g_order_flags[ORDER_COUNT];
static MainWin orders_window;

extern void MainWin_MenuReleaseOrders(MainWin *window);
extern void MainWin_RightMouseClick(int x, int y);

/* Before each case the orders' flags hold their pattern.
 * case:   the handle of the main window's menu (16-bit)
 * answer: the orders' flags afterwards (one byte each), how many calls were made on the
 *         system (one byte) and the calls */
static void run_MainWin_MenuReleaseOrders_cases(void)
{
    i16 handle;

    while (read_exactly(&handle, sizeof handle)) {
        fill_with_pattern(&orders_window, sizeof orders_window, 73);
        fill_with_pattern(g_order_flags, sizeof g_order_flags, 74);
        orders_window.menu.hmenu = handle;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        MainWin_MenuReleaseOrders(&orders_window);
        write_exactly(g_order_flags, sizeof g_order_flags);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* MainWin_CheckMenuItems
 * Before each case the orders' flags hold their pattern, and units 0 and 1 are the same unit
 * on a map MENU_MAP_COLUMNS by MENU_MAP_ROWS whose squares are all nought but the unit's.
 * case:   the handle of the main window's menu; the view mode; the unit selected; the unit's
 *         kind, specialty and cargo count; its column | row<<8; its square's terrain byte
 *         and feature | holder<<8; the colonies recorded; the column | row<<8 of the first
 *         (the second is on the unit's square); and the job and holds of the unit's kind
 *         (16-bit each)
 * answer: the orders' flags afterwards (one byte each), how many calls were made on the
 *         system (one byte) and the calls */
#define MENU_MAP_COLUMNS 40
#define MENU_MAP_ROWS 70

static unsigned char menu_planes[3][MENU_MAP_COLUMNS * MENU_MAP_ROWS];

static void run_MainWin_CheckMenuItems_cases(void)
{
    struct {
        i16 handle;
        i16 view_mode;
        i16 selected_unit;
        i16 kind;
        i16 specialty;
        i16 cargo_count;
        i16 place;
        i16 terrain;
        i16 feature_and_holder;
        i16 colony_count;
        i16 colony_place;
        i16 job;
        i16 holds;
    } menu;
    int x;
    int y;
    int unit;

    while (read_exactly(&menu, sizeof menu)) {
        fill_with_pattern(&orders_window, sizeof orders_window, 73);
        fill_with_pattern(g_order_flags, sizeof g_order_flags, 74);
        orders_window.menu.hmenu = menu.handle;
        g_map_size.w = MENU_MAP_COLUMNS;
        g_map_size.h = MENU_MAP_ROWS;
        __builtin_memset(menu_planes, 0, sizeof menu_planes);
        g_plane0 = menu_planes[0];
        g_plane1 = menu_planes[1];
        g_plane2 = menu_planes[2];
        x = menu.place & 0xff;
        y = (menu.place >> 8) & 0xff;
        if (x < MENU_MAP_COLUMNS && y < MENU_MAP_ROWS) {
            menu_planes[0][y * MENU_MAP_COLUMNS + x] = (unsigned char)menu.terrain;
            menu_planes[1][y * MENU_MAP_COLUMNS + x] = (unsigned char)menu.feature_and_holder;
            menu_planes[2][y * MENU_MAP_COLUMNS + x] = (unsigned char)(menu.feature_and_holder >> 8);
        }
        for (unit = 0; unit < 2; unit++) {
            __builtin_memset(&g_units[unit], 0, sizeof g_units[unit]);
            g_units[unit].type = (unsigned char)menu.kind;
            g_units[unit].spec = (char)menu.specialty;
            g_units[unit].cargo_count = (unsigned char)menu.cargo_count;
            g_units[unit].x = (unsigned char)x;
            g_units[unit].y = (unsigned char)y;
        }
        g_unit_types[menu.kind].holds = (unsigned char)menu.holds;
        g_unit_type_class[menu.kind] = (signed char)menu.job;
        __builtin_memset(&g_colonies[0], 0, 2 * sizeof g_colonies[0]);
        g_colonies[0].x = (unsigned char)menu.colony_place;
        g_colonies[0].y = (unsigned char)(menu.colony_place >> 8);
        g_colonies[1].x = (unsigned char)x;
        g_colonies[1].y = (unsigned char)y;
        g_game.colony_count = menu.colony_count;
        g_game.view_mode = menu.view_mode;
        g_game.selected_unit = menu.selected_unit;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        MainWin_CheckMenuItems(&orders_window);
        write_exactly(g_order_flags, sizeof g_order_flags);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* The main window's event is handled.
 * case:   the main window's window (32-bit); the handle of its menu, the menu the system
 *         gives as opening from it, and where the click was, across and down (16-bit each)
 * answer: how many calls were made on the system (one byte) and the calls */
static void run_MainWin_RightMouseClick_cases(void)
{
    struct {
        far_ref window;
        i16 handle;
        i16 submenu;
        i16 click[2];
    } __attribute__((packed)) click_given;

    while (read_exactly(&click_given, sizeof click_given)) {
        fill_with_pattern(&orders_window, sizeof orders_window, 75);
        ((Screen *)&orders_window)->win = (void *)click_given.window;
        orders_window.menu.hmenu = click_given.handle;
        given.system_answer = (far_ref)(u16)click_given.submenu;
        g_current_window = &orders_window;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        MainWin_RightMouseClick(click_given.click[0], click_given.click[1]);
        g_current_window = 0;
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

__attribute__((weak)) void *g_colony_window_ptr;
__attribute__((weak)) int g_colony_ctl_visible;
extern void ColonyWin_TimerProc(void);

/* Where the colony screen keeps the button that blinks is found by hiding it in a screen
 * whose every 16-bit place holds its own number: the handle the system is given says
 * which place the button's handle is at.
 * case:   whether the button is shown beforehand, and the handle of its own window
 *         (16-bit each)
 * answer: whether the button is shown afterwards (16-bit), how many calls were made on
 *         the system (one byte) and the calls */
static void run_ColonyWin_TimerProc_cases(void)
{
    static i16 screen_places[SCREEN_OBJECT_BYTES / 2];
    i16 timer_given[2];
    int place;
    int handle_place;

    for (place = 0; place < SCREEN_OBJECT_BYTES / 2; place++)
        screen_places[place] = place;
    g_colony_window_ptr = screen_places;
    g_colony_ctl_visible = 1;
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    ColonyWin_TimerProc();
    handle_place = noted[0].numbers[0];
    while (read_exactly(timer_given, sizeof timer_given)) {
        __builtin_memset(screen_places, UNTOUCHED_BYTE, sizeof screen_places);
        screen_places[handle_place] = timer_given[1];
        g_colony_ctl_visible = timer_given[0];
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        ColonyWin_TimerProc();
        write_i16(g_colony_ctl_visible);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* A runner may have the ports the system makes given rows: MADE_PORT_ROWS over an area and
 * SIZED_PORT_ROWS over a width and a height. */
#define MADE_PORT_ROWS ((void *)0x10603800)
#define SIZED_PORT_ROWS ((void *)0x10603700)
static int made_ports_get_rows;

/* The system makes a drawing port anew: noted with the surface the port has and the area,
 * and answered with the case's one answer. The port is left as it is, but for its rows where
 * the runner asks for them. */
__attribute__((weak)) int GRPort_Init(GRPort *port, void *area)
{
    note_area(note_call(INIT_PORT, port->win), area);
    if (made_ports_get_rows)
        port->rows = MADE_PORT_ROWS;
    return (i16)given.system_answer;
}

/* The system makes a drawing port anew over a width and a height: noted with the surface
 * the port has, and answered with the case's one answer. The port is left as it is, but for
 * its rows where the runner asks for them. */
__attribute__((weak)) int GRPort_Init_wh(void *port, int width, int height)
{
    struct noted_call *note = note_call(INIT_PORT_SIZED, ((GRPort *)port)->win);

    note->numbers[0] = width;
    note->numbers[1] = height;
    if (made_ports_get_rows)
        ((GRPort *)port)->rows = SIZED_PORT_ROWS;
    return (i16)given.system_answer;
}

/* case:   the surface of the drawing port (32-bit) and what the system answers (16-bit)
 * answer: how many bytes of the port changed (16-bit); how many calls were made on the
 *         system (one byte) and the calls */
static void run_port_setup_cases(void (*set_port_up)(void *))
{
    struct {
        far_ref surface;
        i16 answer;
    } __attribute__((packed)) setup_given;
    GRPort port;
    GRPort port_before;
    int position;
    int changed_bytes;

    while (read_exactly(&setup_given, sizeof setup_given)) {
        __builtin_memset(&port, UNTOUCHED_BYTE, sizeof port);
        port.win = (void *)setup_given.surface;
        port_before = port;
        given.system_answer = (unsigned short)setup_given.answer;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        set_port_up(&port);
        changed_bytes = 0;
        for (position = 0; position < (int)sizeof port; position++)
            changed_bytes += ((char *)&port)[position] != ((char *)&port_before)[position];
        write_i16(changed_bytes);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

#define PORT_SETUP_RUNNER(routine) \
    static void run_##routine##_cases(void) { run_port_setup_cases(routine); }

PORT_SETUP_RUNNER(GRPort_Init_wh_1008_d6e7)
PORT_SETUP_RUNNER(GRPort_Init_wh_1010_ee8c)
PORT_SETUP_RUNNER(GRPort_Init_wh_1020_af30)
PORT_SETUP_RUNNER(GRPort_Init_wh_1040_b0c8)
PORT_SETUP_RUNNER(GRPort_Init_wh_1048_e613)
PORT_SETUP_RUNNER(GRPort_Init_wh_1050_91ea)
PORT_SETUP_RUNNER(GRPort_Init_wh_1058_c064)
PORT_SETUP_RUNNER(GRPort_Init_wh_1060_65fc)
PORT_SETUP_RUNNER(GRPort_Init_wh_1060_88c7)

/* The two classes' own ResizePort, which only the C++ compiler builds, under the names it
 * gives them. */
extern int resize_port_of_game_window(void *game_window, RECT *area)
    __asm__("_ZN7GameWin14ResizePort_ownEP4RECT");
extern int resize_port_alone(void *port, RECT *area) __asm__("_ZN6GRPort14ResizePort_ownEP4RECT");

/* case:   the window and the surface of its drawing port (32-bit each); whether there is
 *         an area (16-bit) and its edges (16-bit each); what the system answers (16-bit)
 * answer: what the routine gives (16-bit); how many bytes of the window object changed
 *         (16-bit); how many calls were made on the system (one byte) and the calls */
static void run_resize_port_cases(int (*resize_port)(void *, RECT *))
{
    static char object[SCREEN_OBJECT_BYTES];
    static char object_before[SCREEN_OBJECT_BYTES];
    struct {
        far_ref window;
        far_ref surface;
        i16 has_area;
        i16 edges[4];
        i16 answer;
    } __attribute__((packed)) resize_given;
    RECT area;
    int position;
    int changed_bytes;

    while (read_exactly(&resize_given, sizeof resize_given)) {
        __builtin_memset(object, UNTOUCHED_BYTE, sizeof object);
        ((GRPort *)object)->win = (void *)resize_given.surface;
        ((DialogWin *)(object + PORT_DIALOG_BASE))->win = (void *)resize_given.window;
        __builtin_memcpy(object_before, object, sizeof object);
        area.left = resize_given.edges[0];
        area.top = resize_given.edges[1];
        area.right = resize_given.edges[2];
        area.bottom = resize_given.edges[3];
        given.system_answer = (unsigned short)resize_given.answer;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        write_i16(resize_port(object, resize_given.has_area ? &area : 0));
        changed_bytes = 0;
        for (position = 0; position < (int)sizeof object; position++)
            changed_bytes += object[position] != object_before[position];
        write_i16(changed_bytes);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

static void run_GameWin_ResizePort_cases(void) { run_resize_port_cases(resize_port_of_game_window); }
static void run_GRPort_ResizePort_cases(void) { run_resize_port_cases(resize_port_alone); }

#define GAME_WINDOW_CLASS_TAG 1

/* The one routine the original looks up in a drawing port, which the C port picks by the
 * tag at the port's start. */
int resize_port_by_class(GRPort *port, RECT *area) __asm__("_ZN6GRPort10ResizePortEP4RECT");
__attribute__((weak)) int resize_port_by_class(GRPort *port, RECT *area)
{
    if (port->vptr == GAME_WINDOW_CLASS_TAG)
        return resize_port_of_game_window(port, area);
    return resize_port_alone(port, area);
}

/* The C entry to the game window's own ResizePort, which the C port keeps in its glue. */
__attribute__((weak)) void GameWin_ResizePort(GameWin *game_window, void *area)
{
    resize_port_of_game_window(game_window, area);
}

#define TEXT_OF_EVERY_CONTROL "Typed in"

/* How many of the copies to come give an empty text. */
static int empty_window_texts;

/* The system copies the text of a control's window: noted, and every control has the
 * same text, but for the first empty_window_texts copies, which are empty. */
__attribute__((weak)) void get_window_text(int handle, char *text)
{
    note_call(COPY_WINDOW_TEXT, 0)->numbers[0] = handle;
    if (empty_window_texts > 0) {
        empty_window_texts--;
        text[0] = 0;
        return;
    }
    __builtin_memcpy(text, TEXT_OF_EVERY_CONTROL, sizeof TEXT_OF_EVERY_CONTROL);
}

#define TEXT_BUFFER_BYTES 16

/* The system copies a line of a list box: noted with the handle and the line, and every
 * line is the same text. */
__attribute__((weak)) void listbox_get_text_1070_54b4(unsigned handle, int line, char *text)
{
    struct noted_call *note = note_call(COPY_LIST_LINE, 0);

    note->numbers[0] = handle;
    note->numbers[1] = line;
    __builtin_memcpy(text, TEXT_OF_EVERY_CONTROL, sizeof TEXT_OF_EVERY_CONTROL);
}

/* The system copies the line picked in a list box: noted with the handle, and every line
 * is the same text. */
__attribute__((weak)) void listbox_sel_text(int handle, char *text)
{
    note_call(COPY_PICKED_LIST_LINE, 0)->numbers[0] = handle;
    __builtin_memcpy(text, TEXT_OF_EVERY_CONTROL, sizeof TEXT_OF_EVERY_CONTROL);
}

/* case:   the handle of the list box's own window (16-bit)
 * answer: as for ctl_get_text */
static void run_ctl_sel_text_cases(void)
{
    DlgControl control;
    char text[TEXT_BUFFER_BYTES];
    i16 handle;

    while (read_exactly(&handle, sizeof handle)) {
        __builtin_memset(&control, UNTOUCHED_BYTE, sizeof control);
        control.hwnd = handle;
        __builtin_memset(text, UNTOUCHED_BYTE, sizeof text);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        ctl_sel_text(&control, text);
        write_exactly(text, sizeof text);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* The system adds a line to a list box: noted with the handle and the text. */
__attribute__((weak)) void listbox_add_string(unsigned handle, const char *text)
{
    struct noted_call *note = note_call(ADD_LIST_LINE, 0);

    note->numbers[0] = handle;
    note_text(note, text);
}

/* case:   the handle of the list box's own window and the line (16-bit each)
 * answer: as for ctl_get_text */
static void run_listbox_get_text_1050_8d5d_cases(void)
{
    DlgControl control;
    char text[TEXT_BUFFER_BYTES];
    i16 handle_and_line[2];

    while (read_exactly(handle_and_line, sizeof handle_and_line)) {
        __builtin_memset(&control, UNTOUCHED_BYTE, sizeof control);
        control.hwnd = handle_and_line[0];
        __builtin_memset(text, UNTOUCHED_BYTE, sizeof text);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        listbox_get_text_1050_8d5d(&control, handle_and_line[1], text);
        write_exactly(text, sizeof text);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* case:   the handle of the list box's own window and how many lines it holds (16-bit
 *         each); the text, ended by a zero byte, in TITLE_BYTES bytes
 * answer: how many lines it holds afterwards (16-bit); how many calls were made on the
 *         system (one byte) and the calls */
static void run_obj_forward_and_count_cases(void)
{
    SListBox list_box;
    struct {
        i16 handle;
        i16 count;
        char text[TITLE_BYTES];
    } __attribute__((packed)) line_given;

    while (read_exactly(&line_given, sizeof line_given)) {
        __builtin_memset(&list_box, UNTOUCHED_BYTE, sizeof list_box);
        list_box.hwnd = line_given.handle;
        list_box.count = line_given.count;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        obj_forward_and_count(&list_box, line_given.text);
        write_i16(list_box.count);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* case:   the handle of the control's own window (16-bit)
 * answer: the TEXT_BUFFER_BYTES bytes the text is copied into, which hold UNTOUCHED_BYTE
 *         before; how many calls were made on the system (one byte) and the calls */
static void run_ctl_get_text_cases(void)
{
    DlgControl control;
    char text[TEXT_BUFFER_BYTES];
    i16 handle;

    while (read_exactly(&handle, sizeof handle)) {
        __builtin_memset(&control, UNTOUCHED_BYTE, sizeof control);
        control.hwnd = handle;
        __builtin_memset(text, UNTOUCHED_BYTE, sizeof text);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        ctl_get_text(&control, text);
        write_exactly(text, sizeof text);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* popup_get_edit_text: the popup has EDIT_BOXES boxes for typing in.
 * case:   the handle of each box's own window, then which box is asked for (16-bit each)
 * answer: as for ctl_get_text */
#define EDIT_BOXES 3

static SEditBox edit_boxes[EDIT_BOXES];

static void give_popup_edit_boxes(const i16 *handles)
{
    int box;

    __builtin_memset(edit_boxes, UNTOUCHED_BYTE, sizeof edit_boxes);
    for (box = 0; box < EDIT_BOXES; box++)
        ((DlgControl *)&edit_boxes[box])->hwnd = handles[box];
    popup.edit_boxes = edit_boxes;
}

static void run_popup_get_edit_text_cases(void)
{
    i16 given_numbers[EDIT_BOXES + 1];
    char text[TEXT_BUFFER_BYTES];

    while (read_exactly(given_numbers, sizeof given_numbers)) {
        give_popup_edit_boxes(given_numbers);
        __builtin_memset(text, UNTOUCHED_BYTE, sizeof text);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        popup_get_edit_text(&popup, given_numbers[EDIT_BOXES], text);
        write_exactly(text, sizeof text);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* popup_get_first_edit_text:
 * case:   the handle of each box's own window (16-bit each)
 * answer: as for ctl_get_text */
static void run_popup_get_first_edit_text_cases(void)
{
    i16 handles[EDIT_BOXES];
    char text[TEXT_BUFFER_BYTES];

    while (read_exactly(handles, sizeof handles)) {
        give_popup_edit_boxes(handles);
        __builtin_memset(text, UNTOUCHED_BYTE, sizeof text);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        popup_get_first_edit_text(&popup, text);
        write_exactly(text, sizeof text);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* case:   the window object's window (32-bit); the style (16-bit); the title in TITLE_BYTES
 *         bytes ended by a zero byte; the place across, down, wide and high and the handle
 *         of the palette (16-bit each); the window the system makes and the window of the
 *         object that owns the new one (32-bit each)
 * answer: the object's window and style (32-bit, 16-bit); where its table of colours is
 *         (32-bit, nought when it is the table given); how many other bytes of the object
 *         changed (16-bit); how many calls were made on the system (one byte) and the calls */
static struct {
    far_ref window;
    i16 style;
    char title[TITLE_BYTES];
    i16 place[4];
    u16 palette;
    far_ref window_made;
    far_ref owner_window;
} __attribute__((packed)) init_given;
static CTable init_colors;
static Screen init_owner;
static Screen init_screen_before;

static int read_window_making_case(void)
{
    if (!read_exactly(&init_given, sizeof init_given))
        return 0;
    __builtin_memset(&initialised_screen, UNTOUCHED_BYTE, sizeof initialised_screen);
    initialised_screen.win = (void *)init_given.window;
    init_screen_before = initialised_screen;
    fill_with_pattern(&init_owner, sizeof init_owner, 55);
    init_owner.win = (void *)init_given.owner_window;
    fill_with_pattern(&init_colors, sizeof init_colors, 54);
    init_colors.hpal = init_given.palette;
    given.system_answer = init_given.window_made;
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    return 1;
}

static void write_window_making_answer(void)
{
    far_ref window_kept = (far_ref)initialised_screen.win;
    i16 style_kept = initialised_screen.style;
    far_ref table_kept = initialised_screen.ctable == (void *)&init_colors
                             ? 0
                             : (far_ref)initialised_screen.ctable;
    int position;
    int changed_bytes = 0;

    initialised_screen.win = init_screen_before.win;
    initialised_screen.style = init_screen_before.style;
    initialised_screen.ctable = init_screen_before.ctable;
    for (position = 0; position < (int)sizeof initialised_screen; position++)
        changed_bytes +=
            ((char *)&initialised_screen)[position] != ((char *)&init_screen_before)[position];
    write_exactly(&window_kept, sizeof window_kept);
    write_i16(style_kept);
    write_exactly(&table_kept, sizeof table_kept);
    write_i16(changed_bytes);
    write_exactly(&calls_made, 1);
    write_exactly(noted, sizeof noted);
}

#define WINDOW_MAKING_ARGUMENTS                                                                \
    &initialised_screen, init_given.title, init_given.style, init_given.place[0],              \
        init_given.place[1], init_given.place[2], init_given.place[3]
#define WINDOW_MAKING_RUNNER(routine, ...)                                                     \
    static void run_##routine##_cases(void)                                                    \
    {                                                                                          \
        while (read_window_making_case()) {                                                    \
            routine(WINDOW_MAKING_ARGUMENTS __VA_ARGS__);                                      \
            write_window_making_answer();                                                      \
        }                                                                                      \
    }

WINDOW_MAKING_RUNNER(Screen_Init, , &init_colors)
WINDOW_MAKING_RUNNER(build_window_owned, , &init_colors, &init_owner)
WINDOW_MAKING_RUNNER(build_movie_window_1060_a56b)
WINDOW_MAKING_RUNNER(build_movie_window_1060_a5ef, , &init_owner)

/* case:   as for WINDOW_MAKING_RUNNER
 * answer: as for WINDOW_MAKING_RUNNER, of the window object's Screen part; then how many
 *         bytes of its EventTable part are not nought (16-bit), and how many of its other
 *         bytes changed (16-bit) */
static EventWin initialised_event_window;

/* Writes the answer for a window object of `size` bytes whose Screen part is at
 * `screen_at`, and which held `before` before its window was made. */
static void write_made_object_answer(char *object, char *before, int size, int screen_at)
{
    int table_at = screen_at + PORT_SCREEN_DSIZE;
    int table_end = table_at + (int)sizeof(EventTable);
    int position;
    int table_bytes_left = 0;
    int changed_bytes = 0;

    __builtin_memcpy(&initialised_screen, object + screen_at, sizeof initialised_screen);
    write_window_making_answer();
    for (position = table_at; position < table_end; position++)
        table_bytes_left += object[position] != 0;
    for (position = 0; position < size; position++) {
        if (position >= screen_at && position < table_end)
            continue;
        changed_bytes += object[position] != before[position];
    }
    write_i16(table_bytes_left);
    write_i16(changed_bytes);
}

static char made_object_before[sizeof(GameWin)];

#define EVENT_WINDOW_MAKING_RUNNER(routine, ...)                                               \
    static void run_##routine##_cases(void)                                                    \
    {                                                                                          \
        object_initialised = &initialised_event_window;                                        \
        while (read_window_making_case()) {                                                    \
            __builtin_memset(&initialised_event_window, UNTOUCHED_BYTE,                        \
                             sizeof initialised_event_window);                                 \
            __builtin_memcpy(&initialised_event_window, &initialised_screen,                   \
                             sizeof initialised_screen);                                       \
            __builtin_memcpy(made_object_before, &initialised_event_window,                    \
                             sizeof initialised_event_window);                                 \
            routine((char *)&initialised_event_window, init_given.title, init_given.style,      \
                    init_given.place[0], init_given.place[1], init_given.place[2],             \
                    init_given.place[3], &init_colors __VA_ARGS__);                            \
            write_made_object_answer((char *)&initialised_event_window, made_object_before,    \
                                     sizeof initialised_event_window, 0);                      \
        }                                                                                      \
        object_initialised = &initialised_screen;                                              \
    }

/* case:   as for WINDOW_MAKING_RUNNER
 * answer: as for EVENT_WINDOW_MAKING_RUNNER, of the game window object's dialog part, with
 *         the bytes of its other parts counted among its other bytes. Its drawing port's
 *         surface is GAME_WINDOW_SURFACE. */
#define GAME_WINDOW_SURFACE 0x0d0d0002
static GameWin initialised_game_window;

#define GAME_WINDOW_MAKING_RUNNER(routine, ...)                                                \
    static void run_##routine##_cases(void)                                                    \
    {                                                                                          \
        char *dialog_part = (char *)&initialised_game_window + PORT_DIALOG_BASE;               \
                                                                                               \
        game_window_initialised = (char *)&initialised_game_window;                            \
        object_initialised = dialog_part;                                                      \
        while (read_window_making_case()) {                                                    \
            __builtin_memset(&initialised_game_window, UNTOUCHED_BYTE,                         \
                             sizeof initialised_game_window);                                  \
            ((GRPort *)initialised_game_window.port)->win = (void *)GAME_WINDOW_SURFACE;       \
            __builtin_memcpy(dialog_part, &initialised_screen, sizeof initialised_screen);     \
            __builtin_memcpy(made_object_before, &initialised_game_window,                     \
                             sizeof initialised_game_window);                                  \
            routine(&initialised_game_window, init_given.title, init_given.style,              \
                    init_given.place[0], init_given.place[1], init_given.place[2],             \
                    init_given.place[3], &init_colors __VA_ARGS__);                            \
            write_made_object_answer((char *)&initialised_game_window, made_object_before,     \
                                     sizeof initialised_game_window, PORT_DIALOG_BASE);        \
        }                                                                                      \
        game_window_initialised = 0;                                                           \
        object_initialised = &initialised_screen;                                              \
    }

GAME_WINDOW_MAKING_RUNNER(GameWin_Init, , &init_owner)
GAME_WINDOW_MAKING_RUNNER(build_window_with_port)

/* case:   as for WINDOW_MAKING_RUNNER
 * answer: as for EVENT_WINDOW_MAKING_RUNNER or GAME_WINDOW_MAKING_RUNNER, the window
 *         object's menu object left out of its other bytes; then where that menu object is
 *         (32-bit, MENU_OBJECT_MARK for the menu handed over). The menu's handle is
 *         MADE_WINDOW_MENU. */
#define MADE_WINDOW_MENU 0x0e1e
extern void init_and_set_1060_9e4d(void *o, char *name, int style, int x, int y, int w, int h,
                                   void *pal, void *p);
extern void init_and_set_1060_a11e(char *o, char *name, int style, int x, int y, int w, int h,
                                   void *pal, void *parent);
extern void init_and_set_1060_988e(void *o, char *name, int style, int x, int y, int w, int h,
                                   void *pal, void *p);
extern void init_and_set_1060_9931(void *o, char *name, int style, int x, int y, int w, int h,
                                   void *pal, void *parent, void *p);
extern void init_and_set_1060_9f01(void *o, char *name, int style, int x, int y, int w, int h,
                                   void *pal, void *parent, void *p);
extern void init_and_set_1060_a1f6(char *o, char *name, int style, int x, int y, int w, int h,
                                   void *pal, void *parent, void *p);

static void write_menu_making_answer(char *object, int size, int screen_at)
{
    EventWin *events = (EventWin *)(object + screen_at);
    EventWin *events_before = (EventWin *)(made_object_before + screen_at);
    far_ref menu_object =
        events->menu == (void *)&menu ? MENU_OBJECT_MARK : (far_ref)events->menu;

    events->menu = events_before->menu;
    write_made_object_answer(object, made_object_before, size, screen_at);
    write_exactly(&menu_object, sizeof menu_object);
}

#define EVENT_WINDOW_MENU_MAKING_RUNNER(routine, ...)                                          \
    static void run_##routine##_cases(void)                                                    \
    {                                                                                          \
        menu.hmenu = MADE_WINDOW_MENU;                                                         \
        object_initialised = &initialised_event_window;                                        \
        while (read_window_making_case()) {                                                    \
            __builtin_memset(&initialised_event_window, UNTOUCHED_BYTE,                        \
                             sizeof initialised_event_window);                                 \
            __builtin_memcpy(&initialised_event_window, &initialised_screen,                   \
                             sizeof initialised_screen);                                       \
            __builtin_memcpy(made_object_before, &initialised_event_window,                    \
                             sizeof initialised_event_window);                                 \
            routine((void *)&initialised_event_window, init_given.title, init_given.style,      \
                    init_given.place[0], init_given.place[1], init_given.place[2],             \
                    init_given.place[3], &init_colors __VA_ARGS__, &menu);                     \
            write_menu_making_answer((char *)&initialised_event_window,                        \
                                     sizeof initialised_event_window, 0);                      \
        }                                                                                      \
        object_initialised = &initialised_screen;                                              \
    }

#define GAME_WINDOW_MENU_MAKING_RUNNER(routine, ...)                                           \
    static void run_##routine##_cases(void)                                                    \
    {                                                                                          \
        char *dialog_part = (char *)&initialised_game_window + PORT_DIALOG_BASE;               \
                                                                                               \
        menu.hmenu = MADE_WINDOW_MENU;                                                         \
        game_window_initialised = (char *)&initialised_game_window;                            \
        object_initialised = dialog_part;                                                      \
        while (read_window_making_case()) {                                                    \
            __builtin_memset(&initialised_game_window, UNTOUCHED_BYTE,                         \
                             sizeof initialised_game_window);                                  \
            ((GRPort *)initialised_game_window.port)->win = (void *)GAME_WINDOW_SURFACE;       \
            __builtin_memcpy(dialog_part, &initialised_screen, sizeof initialised_screen);     \
            __builtin_memcpy(made_object_before, &initialised_game_window,                     \
                             sizeof initialised_game_window);                                  \
            routine((void *)&initialised_game_window, init_given.title, init_given.style,      \
                    init_given.place[0], init_given.place[1], init_given.place[2],             \
                    init_given.place[3], &init_colors __VA_ARGS__, &menu);                     \
            write_menu_making_answer((char *)&initialised_game_window,                         \
                                     sizeof initialised_game_window, PORT_DIALOG_BASE);        \
        }                                                                                      \
        game_window_initialised = 0;                                                           \
        object_initialised = &initialised_screen;                                              \
    }

/* SuperWin_Init: a window that shows a picture over the desktop, every byte of it
 * UNTOUCHED_BYTE but for its drawing port's surface, which is GAME_WINDOW_SURFACE.
 * case:   the window the system makes (32-bit); the desktop's edges and the handle of the
 *         game's palette (16-bit each); whether the game's modal wait is done (one byte)
 * answer: whether the modal wait is done (one byte); the colours kept (SUPER_COLOR_BYTES
 *         bytes); for the window of the picture and then the window as large as the desktop:
 *         its window and style (32-bit, 16-bit), whether it draws with the game's colours,
 *         and whether a click of the left button, of the right button and a key reach the
 *         SuperWin's routines (one byte each), and how many other bytes of its table are not
 *         nought (16-bit); how many calls were made on the system (one byte) and the calls */
#define SUPER_COLOR_BYTES 0x2c4
extern void SuperWin_Init(SuperWin *o);
extern void SuperWin_LeftMouseDown(void);
extern void SuperWin_RightMouseDown(void);
extern void SuperWin_KeyDown(void);

static void write_flag(int flag)
{
    unsigned char byte = flag != 0;

    write_exactly(&byte, 1);
}

static void write_super_part_answer(Screen *screen, EventTable *table)
{
    void **slots = (void **)table;
    int slot;
    int other_bytes = 0;

    write_exactly(&screen->win, sizeof(far_ref));
    write_i16(screen->style);
    write_flag(screen->ctable == (void *)&g_game_palette);
    write_flag(table->on_lclick == (void *)SuperWin_LeftMouseDown);
    write_flag(table->on_rclick == (void *)SuperWin_RightMouseDown);
    write_flag(table->on_keydown_after == (void *)SuperWin_KeyDown);
    table->on_lclick = table->on_rclick = table->on_keydown_after = 0;
    for (slot = 0; slot < (int)(sizeof(EventTable) / sizeof(void *)); slot++)
        other_bytes += slots[slot] != 0 ? (int)sizeof(far_ref) : 0;
    write_i16(other_bytes);
}

static void run_SuperWin_Init_cases(void)
{
    static SuperWin window;
    struct {
        far_ref window_made;
        i16 desktop[4];
        u16 palette;
        signed char modal_done;
    } __attribute__((packed)) super_given;
    char *dialog_part = (char *)&window + PORT_DIALOG_BASE;

    game_window_initialised = (char *)&window;
    object_initialised = dialog_part;
    super_backdrop_initialised = window.win;
    while (read_exactly(&super_given, sizeof super_given)) {
        __builtin_memset(&window, UNTOUCHED_BYTE, sizeof window);
        ((GRPort *)window.gamewin)->win = (void *)GAME_WINDOW_SURFACE;
        given.system_answer = super_given.window_made;
        __builtin_memcpy(given.desktop, super_given.desktop, sizeof given.desktop);
        g_game_palette.hpal = super_given.palette;
        g_modal_done = super_given.modal_done;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        SuperWin_Init(&window);
        write_flag(g_modal_done);
        write_exactly(window.palette, SUPER_COLOR_BYTES);
        write_super_part_answer((Screen *)dialog_part,
                                (EventTable *)(dialog_part + PORT_SCREEN_DSIZE));
        write_super_part_answer((Screen *)window.win,
                                (EventTable *)(window.win + PORT_SCREEN_DSIZE));
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    game_window_initialised = 0;
    object_initialised = &initialised_screen;
    super_backdrop_initialised = 0;
}

/* PopupBoxDraw
 * The window object is made as for SuperWin_Init's; the background tile's pictures are
 * numbered from BACKGROUND_TILE_PICTURE. Each slot of the window's table of handlers is
 * written as BORDERED_SLOT_EMPTY, _CLICK, _KEY or _OTHER, for no handler,
 * bordered_win_dismiss_1020_667c, bordered_win_dismiss_1020_665a or any other.
 * case:   where the window is, across and down, and its width and height (16-bit each); the
 *         window the system makes and the main window (32-bit each); the game's palette
 *         (16-bit)
 * answer: whether the bordered window is sent away afterwards (16-bit); each slot of the
 *         table (one byte each); how many calls were made on the system (one byte) and the
 *         calls */
#define BORDERED_SLOT_EMPTY 0
#define BORDERED_SLOT_CLICK 1
#define BORDERED_SLOT_KEY 2
#define BORDERED_SLOT_OTHER 3
#define BACKGROUND_TILE_PICTURE 0x920

static void number_pictures(Sprite *pictures, int count, int first_number);
__attribute__((weak)) int g_4bec;
__attribute__((weak)) void bordered_win_dismiss_1020_667c(void) {}
__attribute__((weak)) void bordered_win_dismiss_1020_665a(void) {}

static void run_PopupBoxDraw_cases(void)
{
    static GameWin window;
    struct {
        i16 place[4];
        far_ref window_made;
        far_ref main_window;
        u16 palette;
    } __attribute__((packed)) box_given;
    char *dialog_part = (char *)&window + PORT_DIALOG_BASE;
    void **slots = (void **)(dialog_part + PORT_SCREEN_DSIZE);
    int slot;

    game_window_initialised = (char *)&window;
    object_initialised = dialog_part;
    number_pictures(&g_background_tile, 1, BACKGROUND_TILE_PICTURE);
    while (read_exactly(&box_given, sizeof box_given)) {
        __builtin_memset(&window, UNTOUCHED_BYTE, sizeof window);
        ((GRPort *)&window)->win = (void *)GAME_WINDOW_SURFACE;
        fill_with_pattern(&g_main_win, sizeof g_main_win, 51);
        ((Screen *)&g_main_win)->win = (void *)box_given.main_window;
        __builtin_memset(&given, 0, sizeof given);
        given.system_answer = box_given.window_made;
        g_game_palette.hpal = box_given.palette;
        g_4bec = 1;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        PopupBoxDraw((char *)&window, box_given.place[0], box_given.place[1],
                     box_given.place[2], box_given.place[3]);
        write_i16((i16)g_4bec);
        for (slot = 0; slot < (int)(sizeof(EventTable) / sizeof(void *)); slot++) {
            unsigned char kind = BORDERED_SLOT_OTHER;

            if (slots[slot] == 0)
                kind = BORDERED_SLOT_EMPTY;
            else if (slots[slot] == (void *)bordered_win_dismiss_1020_667c)
                kind = BORDERED_SLOT_CLICK;
            else if (slots[slot] == (void *)bordered_win_dismiss_1020_665a)
                kind = BORDERED_SLOT_KEY;
            write_exactly(&kind, 1);
        }
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    game_window_initialised = 0;
    object_initialised = &initialised_screen;
}

EVENT_WINDOW_MENU_MAKING_RUNNER(init_and_set_1060_9e4d)
EVENT_WINDOW_MENU_MAKING_RUNNER(init_and_set_1060_988e)
EVENT_WINDOW_MENU_MAKING_RUNNER(init_and_set_1060_9931, , &init_owner)
EVENT_WINDOW_MENU_MAKING_RUNNER(init_and_set_1060_9f01, , &init_owner)
GAME_WINDOW_MENU_MAKING_RUNNER(init_and_set_1060_a11e)
GAME_WINDOW_MENU_MAKING_RUNNER(init_and_set_1060_a1f6, , &init_owner)

EVENT_WINDOW_MAKING_RUNNER(EventWin_Init)
EVENT_WINDOW_MAKING_RUNNER(build_window_1060_9e96, , &init_owner)
EVENT_WINDOW_MAKING_RUNNER(build_window_1060_983a)
EVENT_WINDOW_MAKING_RUNNER(build_window_1060_98d7, , &init_owner)

/* case:   the window object's window and where its table of colours is afterwards
 *         (32-bit each); the handle of the palette of those colours (16-bit)
 * answer: where the window object's table of colours is (32-bit, nought when it is the
 *         table given); how many other bytes of the object changed (16-bit); how many
 *         calls were made on the system (one byte) and the calls */
static void run_screen_set_ctable_cases(void)
{
    static CTable colors;
    struct {
        far_ref window;
        u16 palette;
    } __attribute__((packed)) table_given;
    Screen screen;
    Screen screen_before;
    far_ref table_kept;
    int position;
    int changed_bytes;

    while (read_exactly(&table_given, sizeof table_given)) {
        __builtin_memset(&screen, UNTOUCHED_BYTE, sizeof screen);
        screen.win = (void *)table_given.window;
        screen_before = screen;
        fill_with_pattern(&colors, sizeof colors, 53);
        colors.hpal = table_given.palette;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        screen_set_ctable(&screen, &colors);
        table_kept = screen.ctable == (void *)&colors ? 0 : (far_ref)screen.ctable;
        screen.ctable = screen_before.ctable;
        changed_bytes = 0;
        for (position = 0; position < (int)sizeof screen; position++)
            changed_bytes += ((char *)&screen)[position] != ((char *)&screen_before)[position];
        write_exactly(&table_kept, sizeof table_kept);
        write_i16(changed_bytes);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

__attribute__((weak)) GRPort g_sprite_sheet;

/* The system cuts a picture out of a drawing port: noted with the port's surface, the
 * place, and the height and the colour left out as one long number. */
/* Where a runner sets this, a picture cut out is marked with which cut it was: the left
 * edge of its bounds becomes how many pictures had been cut, this one included, since the
 * runner last set pictures_cut to nought. */
static int extracts_mark_pictures;
static int pictures_cut;

__attribute__((weak)) void Sprite_Extract_mask(Sprite *sprite, void *from, unsigned char transparent,
                                               int x, int y, int width, int height)
{
    struct noted_call *note = note_call(EXTRACT_SPRITE, ((GRPort *)from)->win);

    if (extracts_mark_pictures)
        sprite->bounds.left = (i16)++pictures_cut;

    note->numbers[0] = x;
    note->numbers[1] = y;
    note->numbers[2] = width;
    note->long_number = (unsigned short)height | (far_ref)transparent << 16;
}

/* The original's Sprite_Extract leaves out the colour 0xff, and is noted as the above. */
__attribute__((weak)) void Sprite_Extract(Sprite *sprite, GRPort *from, int x, int y, int width,
                                          int height)
{
    Sprite_Extract_mask(sprite, from, 0xff, x, y, width, height);
}

/* case:   the surface of the sheet (32-bit); the colour left out, the place on the sheet
 *         and the width and height (16-bit each)
 * answer: how many bytes of the sprite changed (16-bit); how many calls were made on the
 *         system (one byte) and the calls */
static void run_sprite_extract_from_sheet_cases(void)
{
    struct {
        far_ref surface;
        i16 numbers[5];
    } __attribute__((packed)) sheet_given;
    Sprite sprite;
    Sprite sprite_before;
    int position;
    int changed_bytes;

    while (read_exactly(&sheet_given, sizeof sheet_given)) {
        fill_with_pattern(&g_sprite_sheet, sizeof g_sprite_sheet, 59);
        g_sprite_sheet.win = (void *)sheet_given.surface;
        __builtin_memset(&sprite, UNTOUCHED_BYTE, sizeof sprite);
        sprite_before = sprite;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        sprite_extract_from_sheet(&sprite, sheet_given.numbers[0], sheet_given.numbers[1],
                                  sheet_given.numbers[2], sheet_given.numbers[3],
                                  sheet_given.numbers[4]);
        changed_bytes = 0;
        for (position = 0; position < (int)sizeof sprite; position++)
            changed_bytes += ((char *)&sprite)[position] != ((char *)&sprite_before)[position];
        write_i16(changed_bytes);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* init_letter_sprites: case: the byte the window about the game is filled with first, never
 * nought. answer: for each picture the routine loads, the logo (1000) and then the letters
 * from 2000 on, how many pictures past the logo it landed, found by the mark the stand-in
 * for Sprite_Init leaves; then how many calls were made on the system (one byte) and the
 * calls. The window is given room past its end for the letters the routine loads beyond
 * those it holds. */
#define ABOUT_WINDOW_ROOM 0x4000
#define LOGO_PICTURE 1000
#define FIRST_LETTER_PICTURE 2000
#define LETTER_PICTURES_LOADED 26
static unsigned char about_window[ABOUT_WINDOW_ROOM];

static int place_of_picture(int number)
{
    int place, after;

    for (place = 0; place + (int)sizeof(Sprite) <= ABOUT_WINDOW_ROOM; place += 2) {
        if (*(i16 *)&about_window[place] != number)
            continue;
        for (after = 2; after < (int)sizeof(Sprite) && about_window[place + after] == 0; after++)
            ;
        if (after == (int)sizeof(Sprite))
            return place;
    }
    return -1;
}

static void run_init_letter_sprites_cases(void)
{
    unsigned char fill;
    int letter, logo_place;

    while (read_exactly(&fill, 1)) {
        __builtin_memset(about_window, fill, sizeof about_window);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        init_letter_sprites((AboutWin *)about_window);
        logo_place = place_of_picture(LOGO_PICTURE);
        write_i16(logo_place < 0 ? -1 : 0);
        for (letter = 0; letter < LETTER_PICTURES_LOADED; letter++) {
            int place = place_of_picture(FIRST_LETTER_PICTURE + letter);

            write_i16(place < 0 || logo_place < 0 ? -1 : (place - logo_place) / (int)sizeof(Sprite));
        }
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

static SScrollBar bar_set_up;

/* The system holds a drawing port's surface in place, and lets it go: noted with the
 * port's surface. The port is left as it is. */
__attribute__((weak)) void MSLockGraf(GRPort *port) { note_call(LOCK_PORT, port->win); }
__attribute__((weak)) void MSUnlockGraf(GRPort *port) { note_call(UNLOCK_PORT, port->win); }

/* The system makes a scroll bar: noted with the area, the style, whether to show it and
 * whether it is for the bar being set up, and answered with the case's one answer. */
__attribute__((weak)) unsigned create_MSScrollBarClass_window(RECT *area, void *bar,
                                                              unsigned long style, int shown)
{
    struct noted_call *note = note_call(INIT_SCROLL_BAR, 0);

    note_area(note, area);
    note->long_number = style;
    note->numbers[0] = shown;
    note->numbers[1] = bar == (void *)&bar_set_up;
    return (unsigned short)given.system_answer;
}

#define FLAG_BEFORE 0x7b7b

/* case:   the bar's id and the four edges of its area (16-bit each); the style (32-bit);
 *         the handle the system answers (16-bit)
 * answer: whether the bar is the first control of its window and has none after it, its
 *         kind, its id, whether its window is the one given, its area's four edges, its
 *         handle in the system (16-bit each), whether it takes the keyboard first (one
 *         byte), the flag set up with it (16-bit); how many calls were made on the
 *         system (one byte) and the calls */
static void run_scrollbar_init_cases(void)
{
    static DialogWin window;
    struct {
        i16 id;
        RECT area;
        int style;
        i16 handle;
    } __attribute__((packed)) bar_given;

    while (read_exactly(&bar_given, sizeof bar_given)) {
        __builtin_memset(&window, UNTOUCHED_BYTE, sizeof window);
        window.first_ctl = 0;
        __builtin_memset(&bar_set_up, UNTOUCHED_BYTE, sizeof bar_set_up);
        bar_set_up.f24 = FLAG_BEFORE;
        given.system_answer = (unsigned short)bar_given.handle;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        scrollbar_init(&bar_set_up, &window, bar_given.id, &bar_given.area, bar_given.style);
        write_i16(window.first_ctl == (DlgControl *)&bar_set_up && bar_set_up.next == 0);
        write_i16(bar_set_up.kind);
        write_i16(bar_set_up.id);
        write_i16(bar_set_up.win == (void *)&window);
        write_exactly(&bar_set_up.rect, sizeof bar_set_up.rect);
        write_i16(bar_set_up.hwnd);
        write_exactly(&bar_set_up.initial_focus, 1);
        write_i16(bar_set_up.f24);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* A game window with its window and the surface of its drawing port.
 * case:   the window and the surface (32-bit each); what the system answers (32-bit)
 * answer: the window afterwards (32-bit); how many other bytes of the object changed
 *         (16-bit); how many calls were made on the system (one byte) and the calls */
struct game_window_case {
    far_ref window;
    far_ref surface;
    far_ref answer;
} __attribute__((packed));

static char game_window_object[SCREEN_OBJECT_BYTES];
static char game_window_object_before[SCREEN_OBJECT_BYTES];

static int read_game_window_case(struct game_window_case *window_given)
{
    if (!read_exactly(window_given, sizeof *window_given))
        return 0;
    __builtin_memset(game_window_object, UNTOUCHED_BYTE, sizeof game_window_object);
    ((GRPort *)game_window_object)->win = (void *)window_given->surface;
    ((DialogWin *)(game_window_object + PORT_DIALOG_BASE))->win = (void *)window_given->window;
    __builtin_memcpy(game_window_object_before, game_window_object, sizeof game_window_object);
    given.system_answer = window_given->answer;
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    return 1;
}

static void write_game_window_answer(void)
{
    DialogWin *dialog = (DialogWin *)(game_window_object + PORT_DIALOG_BASE);
    DialogWin *dialog_before = (DialogWin *)(game_window_object_before + PORT_DIALOG_BASE);
    far_ref window = (far_ref)dialog->win;
    int position;
    int changed_bytes = 0;

    dialog->win = dialog_before->win;
    for (position = 0; position < (int)sizeof game_window_object; position++)
        changed_bytes += game_window_object[position] != game_window_object_before[position];
    write_exactly(&window, sizeof window);
    write_i16(changed_bytes);
    write_exactly(&calls_made, 1);
    write_exactly(noted, sizeof noted);
}

#define RELEASE_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        struct game_window_case window_given; \
\
        while (read_game_window_case(&window_given)) { \
            routine((GameWin *)game_window_object); \
            write_game_window_answer(); \
        } \
    }

RELEASE_RUNNER(win_release_1010_eb42)
RELEASE_RUNNER(win_release_1020_ac61)
RELEASE_RUNNER(win_release_1040_acac)
RELEASE_RUNNER(win_release_1048_e0a1)
RELEASE_RUNNER(win_release_1050_9148)
RELEASE_RUNNER(win_release_1058_bca9)
RELEASE_RUNNER(win_release_1060_659e)

#define WINDOW_COLORS ((void *)0x10603500)

/* The system has a drawing port take colours: noted with the port's surface and whether
 * the colours are the window's. The port is left as it is. */
__attribute__((weak)) void GRPort_ColorSync(GRPort *port, CTable *colors)
{
    note_call(SYNC_PORT_COLORS, port->win)->long_number = (void *)colors == WINDOW_COLORS;
}

/* case:   as for a game window; then how wide and how high its port is, the width and
 *         the height asked for, and whether it has a routine to lay itself out (16-bit
 *         each)
 * answer: 1 where the window is afterwards the one whose event is being handled, 0 where
 *         none is, 2 otherwise (16-bit); then as for a game window */
static void run_GameWin_Resize_cases(void)
{
    struct game_window_case window_given;
    struct {
        i16 port_width;
        i16 port_height;
        i16 width;
        i16 height;
        i16 has_relayout;
    } __attribute__((packed)) resize_given;
    GameWin *game_window = (GameWin *)game_window_object;
    GRPort *port = (GRPort *)game_window_object;
    DialogWin *dialog = (DialogWin *)(game_window_object + PORT_DIALOG_BASE);

    while (read_game_window_case(&window_given)) {
        if (!read_exactly(&resize_given, sizeof resize_given))
            return;
        port->vptr = GAME_WINDOW_CLASS_TAG;
        port->w = resize_given.port_width;
        port->h = resize_given.port_height;
        dialog->ctable = WINDOW_COLORS;
        game_window->relayout = resize_given.has_relayout ? (void *)lay_out_again : 0;
        __builtin_memcpy(game_window_object_before, game_window_object,
                         sizeof game_window_object);
        g_current_window = 0;
        GameWin_Resize(game_window, resize_given.width, resize_given.height);
        write_i16(g_current_window == (void *)dialog ? 1 : g_current_window == 0 ? 0 : 2);
        g_current_window = 0;
        write_game_window_answer();
    }
}

#define SHOWN_HALF_BEFORE 0x0102
#define SHOWN_HALF_BYTES 2

/* case:   as for a game window
 * answer: which half the backdrop shows afterwards (16-bit); then as for a game window,
 *         the bytes of the half shown not counted */
static void run_win_hide_1050_6e73_cases(void)
{
    struct game_window_case window_given;
    BackdropWin *backdrop = (BackdropWin *)game_window_object;

    while (read_game_window_case(&window_given)) {
        backdrop->shown_half = SHOWN_HALF_BEFORE;
        ((BackdropWin *)game_window_object_before)->shown_half = SHOWN_HALF_BEFORE;
        win_hide_1050_6e73(backdrop);
        write_i16(backdrop->shown_half);
        backdrop->shown_half = SHOWN_HALF_BEFORE;
        write_game_window_answer();
    }
}

/* case:   as for a game window, then whether the backdrop's event is being handled (one
 *         byte)
 * answer: what the routine gives and which half the backdrop shows afterwards (16-bit
 *         each); then as for win_hide_1050_6e73 */
extern int hide_owner_window(void);
static void run_hide_owner_window_cases(void)
{
    struct game_window_case window_given;
    BackdropWin *backdrop = (BackdropWin *)game_window_object;
    char is_event_handled;

    while (read_game_window_case(&window_given) && read_exactly(&is_event_handled, 1)) {
        backdrop->shown_half = SHOWN_HALF_BEFORE;
        ((BackdropWin *)game_window_object_before)->shown_half = SHOWN_HALF_BEFORE;
        g_current_window = is_event_handled ? (void *)(game_window_object + PORT_DIALOG_BASE) : 0;
        write_i16(hide_owner_window());
        g_current_window = 0;
        write_i16(backdrop->shown_half);
        backdrop->shown_half = SHOWN_HALF_BEFORE;
        write_game_window_answer();
    }
}

/* The control a case sets up, of whichever kind. */
static union {
    DlgControl control;
    SRegion region;
    SCheckBox check_box;
    SEditBox edit_box;
    SListBox list_box;
    SImageButton image_button;
    SRadioSet radio_set;
} set_up;
static DialogWin set_up_window;

static struct noted_call *note_control_made(enum system_call call, RECT *area, void *made_for,
                                            int shown)
{
    struct noted_call *note = note_call(call, 0);

    note_area(note, area);
    note->numbers[0] = shown;
    note->numbers[1] = made_for == (void *)&set_up;
    return note;
}

/* The system makes a control: noted with the area, whether to show it and whether it is
 * for the control being set up, and answered with the case's one answer. */
__attribute__((weak)) unsigned MSInitRegion(RECT *area, void *region)
{
    note_control_made(INIT_REGION, area, region, 0);
    return (unsigned short)given.system_answer;
}

__attribute__((weak)) unsigned MSInitCheck(RECT *area, void *check_box, const char *text, int shown)
{
    note_text(note_control_made(INIT_CHECK_BOX, area, check_box, shown), text);
    return (unsigned short)given.system_answer;
}

__attribute__((weak)) unsigned create_MSEditBoxClass_window(RECT *area, SEditBox *edit_box,
                                                            unsigned long style, int shown)
{
    note_control_made(INIT_EDIT_BOX, area, edit_box, shown)->long_number = style;
    return (unsigned short)given.system_answer;
}

__attribute__((weak)) unsigned create_MSListBoxClass_window(RECT *area, void *list_box, int shown)
{
    note_control_made(INIT_LIST_BOX, area, list_box, shown);
    return (unsigned short)given.system_answer;
}

__attribute__((weak)) void win_send_settext(unsigned handle, void *text)
{
    struct noted_call *note = note_call(SET_CONTROL_TEXT, 0);

    note->numbers[0] = handle;
    note_text(note, text);
}

#define TEXT_ROW_LETTER_WIDTH 8
#define TEXT_ROW_HEIGHT 13

/* The area a line of text takes: noted, and each letter is TEXT_ROW_LETTER_WIDTH wide and
 * the line TEXT_ROW_HEIGHT high. */
__attribute__((weak)) void text_row_rect(char *text, int x, int y, RECT *area)
{
    struct noted_call *note = note_call(TEXT_ROW_AREA, 0);
    int length = 0;

    note->numbers[0] = x;
    note->numbers[1] = y;
    note_text(note, text);
    while (text[length] != 0)
        length++;
    area->left = x;
    area->top = y;
    area->right = x + TEXT_ROW_LETTER_WIDTH * length;
    area->bottom = y + TEXT_ROW_HEIGHT;
}

/* A control set up as the first of a window.
 * case:   the control's id and the four edges of its area (16-bit each); the handle the
 *         system answers and one more number (16-bit each); a text, ended by a zero byte,
 *         in TITLE_BYTES bytes
 * answer: what the kind of control keeps of its own, written by its runner; whether the
 *         control is the first of its window and has none after it, its kind, its id,
 *         whether its window is the one given, its area's four edges, its handle in the
 *         system (16-bit each), whether it takes the keyboard first (one byte); how many
 *         calls were made on the system (one byte) and the calls */
struct control_case {
    i16 id;
    RECT area;
    i16 handle;
    i16 number;
    char text[TITLE_BYTES];
} __attribute__((packed));

static int read_control_case(struct control_case *control_given)
{
    if (!read_exactly(control_given, sizeof *control_given))
        return 0;
    __builtin_memset(&set_up_window, UNTOUCHED_BYTE, sizeof set_up_window);
    set_up_window.first_ctl = 0;
    __builtin_memset(&set_up, UNTOUCHED_BYTE, sizeof set_up);
    given.system_answer = (unsigned short)control_given->handle;
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    return 1;
}

static void write_control_answer(void)
{
    DlgControl *control = &set_up.control;

    write_i16(set_up_window.first_ctl == control && control->next == 0);
    write_i16(control->kind);
    write_i16(control->id);
    write_i16(control->win == (void *)&set_up_window);
    write_exactly(&control->rect, sizeof control->rect);
    write_i16(control->hwnd);
    write_exactly(&control->initial_focus, 1);
    write_exactly(&calls_made, 1);
    write_exactly(noted, sizeof noted);
}

static void write_routine(intptr_t routine)
{
    unsigned int routine_number = (unsigned int)routine;

    write_exactly(&routine_number, sizeof routine_number);
}

/* answer of its own: the region's five routines (32-bit each) */
#define REGION_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        struct control_case control_given; \
\
        while (read_control_case(&control_given)) { \
            routine((void *)&set_up, (void *)&set_up_window, control_given.id, \
                    &control_given.area); \
            write_routine(set_up.region.on_enter); \
            write_routine(set_up.region.on_leave); \
            write_routine(set_up.region.on_click); \
            write_routine(set_up.region.on_press); \
            write_routine(set_up.region.on_dblclk); \
            write_control_answer(); \
        } \
    }

REGION_RUNNER(sregion_init_1010_e8bc)
REGION_RUNNER(sregion_init_1048_dfb0)
REGION_RUNNER(sregion_init_1050_894a)

/* case:   the area's left and top are where the text starts
 * answer of its own: the check box's routine (32-bit), whether it is checked and whether
 *         it is enabled (16-bit each) */
static void run_checkbox_init_cases(void)
{
    struct control_case control_given;

    while (read_control_case(&control_given)) {
        checkbox_init(&set_up.check_box, &set_up_window, control_given.id,
                      control_given.area.left, control_given.area.top, control_given.text);
        write_routine(set_up.check_box.on_change);
        write_i16(set_up.check_box.checked);
        write_i16(set_up.check_box.enabled);
        write_control_answer();
    }
}

/* answer of its own: nothing */
static void run_edit_box_init_1060_a95b_cases(void)
{
    struct control_case control_given;

    while (read_control_case(&control_given)) {
        edit_box_init_1060_a95b(&set_up.edit_box, &set_up_window, control_given.id,
                                &control_given.area, control_given.text);
        write_control_answer();
    }
}

/* case:   the area's left and bottom are where the box starts, its right is its width
 * answer of its own: the box's routine (32-bit) */
static void run_SEditBox_Init_cases(void)
{
    struct control_case control_given;

    while (read_control_case(&control_given)) {
        SEditBox_Init(&set_up.edit_box, &set_up_window, control_given.id, control_given.area.left,
                      control_given.area.bottom, control_given.area.right, control_given.text);
        write_routine(set_up.edit_box.on_change);
        write_control_answer();
    }
}

/* case:   the one more number is what the routine is given last */
static void run_edit_box_init_1060_a9bc_cases(void)
{
    struct control_case control_given;

    while (read_control_case(&control_given)) {
        edit_box_init_1060_a9bc(&set_up.edit_box, &set_up_window, control_given.id,
                                &control_given.area, control_given.text, control_given.number);
        write_control_answer();
    }
}

/* case:   as SEditBox_Init's, with the one more number what the routine is given last
 * answer of its own: the box's routine (32-bit) */
extern void edit_box_create(SEditBox *edit, void *win, int id, int x, int y, int w, void *text,
                            int style);
static void run_edit_box_create_cases(void)
{
    struct control_case control_given;

    while (read_control_case(&control_given)) {
        edit_box_create(&set_up.edit_box, &set_up_window, control_given.id,
                        control_given.area.left, control_given.area.bottom,
                        control_given.area.right, control_given.text, control_given.number);
        write_routine(set_up.edit_box.on_change);
        write_control_answer();
    }
}

#define SET_UP_COLORS ((void *)0x10603300)
#define PICTURE_SURFACE ((void *)0x10603400)
#define PICTURE_PIXELS ((void *)0x10603500)
#define PICTURE_ROWS ((void *)0x10603600)

/* How large the picture is that the system loads. */
static struct {
    i16 width;
    i16 height;
} picture_given;

/* The system loads a picture into a drawing port: noted with the picture, the first colour
 * and how many colours, and whether the colours go where the window's are kept (one) or
 * are the game's palette (two). The port
 * gets the size of the case's picture, the surface PICTURE_SURFACE, and the pixels and the
 * rows of the system's picture. */
__attribute__((weak)) int GRPort_LoadPicture(GRPort *port, int picture, int first_color,
                                             int color_count, struct logpal *colors)
{
    struct noted_call *note = note_call(LOAD_PICTURE, 0);

    note->numbers[0] = picture;
    note->numbers[1] = first_color;
    note->numbers[2] = color_count;
    note->long_number = (void *)colors == SET_UP_COLORS ? 1 : (void *)colors == (void *)&g_game_palette ? 2 : 0;
    port->w = picture_given.width;
    port->h = picture_given.height;
    port->win = PICTURE_SURFACE;
    port->bits = PICTURE_PIXELS;
    port->rows = PICTURE_ROWS;
    return 1;
}

/* A drawing port ceases to be, which is noted with the surface it has then. (It comes to
 * be through the original GRPort_ctor.) */
__attribute__((weak)) void port_disposed(GRPort *port) __asm__("_ZN6GRPortD1Ev");
__attribute__((weak)) void port_disposed(GRPort *port)
{
    note_call(DISPOSE_PORT, port->win);
}
/* The same, as a part of a larger object ceasing to be. */
extern void part_port_disposed(GRPort *port) __asm__("_ZN6GRPortD2Ev")
    __attribute__((weak, alias("_ZN6GRPortD1Ev")));

/* The handle of the palette the system makes for a colour table. */
#define MADE_PALETTE 0x2e71

/* The system's colours are read into a colour table: nothing the comparison sees, as the
 * port reads them in the call that makes the palette. */
__attribute__((weak)) void palette_init(Palette *palette)
{
    (void)palette;
}

/* The system makes a palette of a colour table's colours: noted, giving MADE_PALETTE. */
__attribute__((weak)) int create_palette(void *colors)
{
    (void)colors;
    note_call(MAKE_PALETTE, 0);
    return MADE_PALETTE;
}

/* The system lets go of a palette: noted with its handle as the first number. */
__attribute__((weak)) void palette_delete(unsigned palette)
{
    note_call(DELETE_PALETTE, 0)->numbers[0] = (i16)palette;
}

/* The system makes a button that shows pictures: noted with the two pictures and whether
 * to show it as the three numbers, with the corner as the left and top of the area and
 * the first colour and how many colours as its right and bottom, and with whether it is
 * for the control being set up. */
__attribute__((weak)) unsigned MSInitImageButton(int x, int y, SImageButton *button,
                                                 int pressed_picture, int released_picture,
                                                 int first_color, int color_count, int shown)
{
    struct noted_call *note = note_call(INIT_IMAGE_BUTTON, 0);
    RECT corner_and_colors = {x, y, first_color, color_count};

    note_area(note, &corner_and_colors);
    note->numbers[0] = pressed_picture;
    note->numbers[1] = released_picture;
    note->numbers[2] = shown;
    note->long_number = (void *)button == (void *)&set_up;
    return (unsigned short)given.system_answer;
}

/* case:   the area's left and top are the button's corner, its right and bottom the first
 *         colour and how many colours; the one more number is the pressed picture and
 *         the released picture is one more than it; then the width and the height of
 *         the picture the system loads (16-bit each)
 * answer of its own: the button's two routines (32-bit each), whether its colours are
 *         the window's (16-bit) and whether it makes its faces anew (one byte) */
#define IMAGE_BUTTON_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        struct control_case control_given; \
\
        while (read_control_case(&control_given)) { \
            if (!read_exactly(&picture_given, sizeof picture_given)) \
                return; \
            set_up_window.ctable = SET_UP_COLORS; \
            routine(&set_up.image_button, &set_up_window, control_given.id, \
                    control_given.area.left, control_given.area.top, control_given.number, \
                    control_given.number + 1, control_given.area.right, \
                    control_given.area.bottom); \
            write_routine(set_up.image_button.on_click); \
            write_routine(set_up.image_button.on_rclick); \
            write_i16(set_up.image_button.ctable == SET_UP_COLORS); \
            write_exactly(&set_up.image_button.reinit_faces, 1); \
            write_control_answer(); \
        } \
    }

IMAGE_BUTTON_RUNNER(image_button_init_1010_e976)
IMAGE_BUTTON_RUNNER(image_button_init_1040_ada4)
IMAGE_BUTTON_RUNNER(image_button_init_1048_d532)
IMAGE_BUTTON_RUNNER(image_button_init_1058_ba40)
IMAGE_BUTTON_RUNNER(image_button_init_1060_645c)

#define LOCKED_MEMORY_BASE 0x10600000u

/* The system makes radio buttons: noted with the area, the columns, the count, whether to
 * show them, whether they are for the control being set up and the first name where
 * there is one. It writes back one more than the count it was given, and answers with
 * the case's one answer kept to the handles the shared stand-in for holding memory
 * knows. */
__attribute__((weak)) short build_radio_buttons(i16 *count_out, RECT *area, int columns,
                                                void *radio_set, int count, char **names,
                                                int shown)
{
    struct noted_call *note = note_call(BUILD_RADIO_BUTTONS, 0);

    note_area(note, area);
    note->numbers[0] = columns;
    note->numbers[1] = count;
    note->numbers[2] = shown;
    note->long_number = radio_set == (void *)&set_up;
    if (count > 0)
        note_text(note, names[0]);
    *count_out = (i16)(count + 1);
    return (short)(given.system_answer % MEMORY_HANDLE_COUNT);
}

/* case:   the area's top is the number of columns; the one more number is how many
 *         names there are, all of them the case's text, and none where it is below nought
 * answer of its own: the set's three routines (32-bit each), its count, columns, item
 *         picked and memory handle (16-bit each), where its memory is (32-bit) and how
 *         often memory was held (one byte) */
static void run_radioset_init_cases(void)
{
    struct control_case control_given;
    char *names[2];
    int handle;

    for (handle = 0; handle < MEMORY_HANDLE_COUNT; handle++)
        memory_by_handle[handle] = (void *)(LOCKED_MEMORY_BASE | handle);
    while (read_control_case(&control_given)) {
        memory_locks_asked = 0;
        names[0] = control_given.text;
        names[1] = control_given.text;
        radioset_init(&set_up.radio_set, &set_up_window, control_given.id, &control_given.area,
                      control_given.area.top, control_given.number < 0 ? 0 : control_given.number,
                      names);
        write_routine(set_up.radio_set.on_change);
        write_routine(set_up.radio_set.on_dblclk);
        write_routine(set_up.radio_set.on_rbutton_down);
        write_i16(set_up.radio_set.count);
        write_i16(set_up.radio_set.cols);
        write_i16(set_up.radio_set.cur_item);
        write_i16(set_up.radio_set.hmem);
        write_routine((intptr_t)set_up.radio_set.items);
        write_exactly(&memory_locks_asked, 1);
        write_control_answer();
    }
}

/* answer of its own: how many lines the list holds (16-bit) */
static void run_listbox_init_cases(void)
{
    struct control_case control_given;

    while (read_control_case(&control_given)) {
        listbox_init(&set_up.list_box, &set_up_window, control_given.id, &control_given.area);
        write_i16(set_up.list_box.count);
        write_control_answer();
    }
}

extern void PediaWin_Done(PediaWin *pedia);

/* case:   the encyclopedia's window, the surfaces of its own drawing port and of its
 *         list's, the main window and the modal window beforehand (32-bit each); whether
 *         the encyclopedia is modal (one byte); what the system answers (16-bit);
 *         whether the encyclopedia is the window whose event is handled (one byte),
 *         which only the click reads
 * answer: the group of entries shown (16-bit), whether the window is modal and set up
 *         (one byte each), whether its modal loop runs (16-bit), the modal window
 *         (32-bit), how many other bytes of the object changed (16-bit), how many calls
 *         were made on the system (one byte) and the calls */
static void run_pedia_close_cases(int is_ok_click)
{
    static PediaWin pedia;
    static PediaWin pedia_before;
    struct {
        far_ref window;
        far_ref surface;
        far_ref list_surface;
        far_ref main_window;
        far_ref modal_window;
        char modal;
        i16 answer;
        char is_event_handled;
    } __attribute__((packed)) done_given;
    EventWin *event_window = (EventWin *)((char *)&pedia + PORT_DIALOG_BASE);
    EventWin *event_window_before = (EventWin *)((char *)&pedia_before + PORT_DIALOG_BASE);
    far_ref modal_window;
    int position;
    int changed_bytes;

    while (read_exactly(&done_given, sizeof done_given)) {
        __builtin_memset(&pedia, UNTOUCHED_BYTE, sizeof pedia);
        ((GRPort *)&pedia)->win = (void *)done_given.surface;
        ((GRPort *)pedia.port)->win = (void *)done_given.list_surface;
        ((GRPort *)pedia.port)->vptr = 0;
        event_window->win = (void *)done_given.window;
        pedia.modal = done_given.modal;
        pedia_before = pedia;
        fill_with_pattern(&g_main_win, sizeof g_main_win, 47);
        ((Screen *)&g_main_win)->win = (void *)done_given.main_window;
        g_modal_win = (EventWin *)done_given.modal_window;
        given.system_answer = (unsigned short)done_given.answer;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        if (is_ok_click) {
            g_current_window = done_given.is_event_handled ? event_window : 0;
            PediaWin_OnOKClick();
        } else {
            PediaWin_Done(&pedia);
        }
        modal_window = (far_ref)g_modal_win;
        write_i16(pedia.category);
        write_exactly(&pedia.modal, 1);
        write_exactly(&pedia.initialised, 1);
        write_i16(event_window->running);
        write_exactly(&modal_window, sizeof modal_window);
        pedia.category = pedia_before.category;
        pedia.initialised = pedia_before.initialised;
        event_window->running = event_window_before->running;
        changed_bytes = 0;
        for (position = 0; position < (int)sizeof pedia; position++)
            changed_bytes += ((char *)&pedia)[position] != ((char *)&pedia_before)[position];
        write_i16(changed_bytes);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

static void run_PediaWin_Done_cases(void) { run_pedia_close_cases(0); }
static void run_PediaWin_OnOKClick_cases(void) { run_pedia_close_cases(1); }

extern void ColChild_ResizeCWin(ColChild *child, int width, int height);

/* case:   as for win_clamp_client_size, then the handle of the title button's own window
 *         (16-bit)
 * answer: the edges of the child window's inside afterwards (16-bit each), how many calls
 *         were made on the system (one byte) and the calls */
static void run_ColChild_ResizeCWin_cases(void)
{
    static char child_bytes[SCREEN_OBJECT_BYTES];
    struct {
        far_ref window;
        i16 least[2];
        i16 greatest[2];
        i16 asked[2];
        i16 button_handle;
    } __attribute__((packed)) resize_given;
    EventWin *event_window = (EventWin *)(child_bytes + PORT_DIALOG_BASE);
    ColChild *child = (ColChild *)child_bytes;

    while (read_exactly(&resize_given, sizeof resize_given)) {
        __builtin_memset(child_bytes, UNTOUCHED_BYTE, sizeof child_bytes);
        event_window->win = (void *)resize_given.window;
        event_window->min_track_w = resize_given.least[0];
        event_window->min_track_h = resize_given.least[1];
        event_window->max_track_w = resize_given.greatest[0];
        event_window->max_track_h = resize_given.greatest[1];
        ((DlgControl *)child->btn)->hwnd = resize_given.button_handle;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        ColChild_ResizeCWin(child, resize_given.asked[0], resize_given.asked[1]);
        write_i16(child->rect.left);
        write_i16(child->rect.top);
        write_i16(child->rect.right);
        write_i16(child->rect.bottom);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* A screen is asked to close, being the window whose event is handled or not.
 * case:   as a closing case; then whether the screen is the window whose event is
 *         handled (16-bit)
 * answer: what the routine gives (16-bit); then as a closing case's answer */
static void run_close_cases(int (*ask_to_close)(void))
{
    static char screen[SCREEN_OBJECT_BYTES];
    static char screen_before[SCREEN_OBJECT_BYTES];
    struct {
        struct closing_case closing;
        i16 is_event_handled;
    } __attribute__((packed)) close_given;
    i16 changed_number;
    int changed_bytes;
    int position;
    int answer;

    while (read_exactly(&close_given, sizeof close_given)) {
        fill_with_pattern(&g_main_win, sizeof g_main_win, 47);
        ((Screen *)&g_main_win)->win = (void *)close_given.closing.main_window;
        g_europe_screen_open = close_given.closing.europe_open;
        __builtin_memset(screen, UNTOUCHED_BYTE, sizeof screen);
        ((DialogWin *)(screen + PORT_DIALOG_BASE))->win = (void *)close_given.closing.window;
        __builtin_memcpy(screen_before, screen, sizeof screen);
        g_current_window = close_given.is_event_handled ? screen + PORT_DIALOG_BASE : 0;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        answer = ask_to_close();
        changed_bytes = 0;
        changed_number = 0;
        for (position = sizeof screen - 1; position >= 0; position--) {
            if (screen[position] == screen_before[position])
                continue;
            changed_bytes++;
            __builtin_memcpy(&changed_number, screen + position, sizeof changed_number);
        }
        write_i16(answer);
        write_i16(changed_bytes);
        write_i16(changed_number);
        write_i16(g_europe_screen_open);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

static int ask_europe_to_close(void) { return EuropeWin_Close(); }
static int ask_colony_to_close(void) { return ColonyWin_Close(); }
static void run_EuropeWin_Close_cases(void) { run_close_cases(ask_europe_to_close); }
static void run_ColonyWin_Close_cases(void) { run_close_cases(ask_colony_to_close); }

__attribute__((weak)) void MSShowMenuBar(void) { note_call(SHOW_MENU_BAR, 0); }
__attribute__((weak)) void MSHideMenuBar(void) { note_call(HIDE_MENU_BAR, 0); }

/* The screen is clicked on its OK button, being the window whose event is handled or not.
 * case:   the modal window (32-bit); whether the screen's modal loop runs, whether the
 *         screen is the window whose event is handled, and the number the click is given
 *         (16-bit each)
 * answer: the modal window afterwards (32-bit); whether the loop runs and how many bytes
 *         of the screen changed (16-bit each); how many calls were made on the system (one
 *         byte) and the calls */
struct ok_click_case {
    far_ref modal_window;
    i16 running;
    i16 is_event_handled;
    i16 number;
} __attribute__((packed));

static void run_ok_click_cases(void (*click_ok)(int number))
{
    static char screen[SCREEN_OBJECT_BYTES];
    static char screen_before[SCREEN_OBJECT_BYTES];
    struct ok_click_case click_given;
    EventWin *window = (EventWin *)(screen + PORT_DIALOG_BASE);
    int changed_bytes;
    int position;

    while (read_exactly(&click_given, sizeof click_given)) {
        __builtin_memset(screen, UNTOUCHED_BYTE, sizeof screen);
        window->running = click_given.running;
        __builtin_memcpy(screen_before, screen, sizeof screen);
        g_modal_win = (EventWin *)click_given.modal_window;
        g_current_window = click_given.is_event_handled ? window : 0;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        click_ok(click_given.number);
        changed_bytes = 0;
        for (position = 0; position < (int)sizeof screen; position++)
            changed_bytes += screen[position] != screen_before[position];
        click_given.modal_window = (far_ref)g_modal_win;
        write_exactly(&click_given.modal_window, sizeof click_given.modal_window);
        write_i16(window->running);
        write_i16(changed_bytes);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

static void click_europe_ok(int number) { EuropeWin_OnOKClick(number); }
static void click_colony_ok(int number) { ColonyWin_OnOKClick(number); }
static void run_EuropeWin_OnOKClick_cases(void) { run_ok_click_cases(click_europe_ok); }
static void run_ColonyWin_OnOKClick_cases(void) { run_ok_click_cases(click_colony_ok); }

/* Where Europe's screen keeps the power it shows is found by closing one: the closing
 * routine writes there and nowhere else in the screen.
 * case:   where the picture is shown in the window (left, top, right, bottom); the power
 *         whose Europe the screen shows; the screen's window and the surface of its port
 *         (32-bit each) (16-bit unless said)
 * answer: the power that is current (16-bit); how many calls were made on the system (one
 *         byte) and the calls */
static void run_EuropeWin_EuropeShowBig_cases(void)
{
    static char screen[SCREEN_OBJECT_BYTES];
    struct {
        i16 shown_at[4];
        i16 nation;
        far_ref window;
        far_ref surface;
    } __attribute__((packed)) band_given;
    ColChild *child = (ColChild *)screen;
    int place_shown = 0;

    __builtin_memset(screen, UNTOUCHED_BYTE, sizeof screen);
    EuropeWin_Done((void *)screen);
    while (screen[place_shown] == UNTOUCHED_BYTE)
        place_shown++;
    while (read_exactly(&band_given, sizeof band_given)) {
        __builtin_memset(screen, UNTOUCHED_BYTE, sizeof screen);
        child->rect.left = band_given.shown_at[0];
        child->rect.top = band_given.shown_at[1];
        child->rect.right = band_given.shown_at[2];
        child->rect.bottom = band_given.shown_at[3];
        __builtin_memcpy(screen + place_shown, &band_given.nation, sizeof band_given.nation);
        ((GRPort *)screen)->win = (void *)band_given.surface;
        ((DialogWin *)(screen + PORT_DIALOG_BASE))->win = (void *)band_given.window;
        set_europe(2);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        EuropeWin_EuropeShowBig((void *)screen);
        write_i16(g_cur_nation);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* case:   the window of the map window's dialog and of its drawing port (32-bit each),
 *         the four edges of its frame, and where the part to show starts, across and
 *         down, with its width and height (16-bit each)
 * answer: how many calls were made on the system (one byte) and the calls, as for a
 *         system case */
static void run_MapWin_ShowMap_cases(void)
{
    struct {
        far_ref window;
        far_ref surface;
        i16 frame[4];
        i16 shown[4];
    } __attribute__((packed)) shown_given;
    GRPort *port = (GRPort *)THE_CHILD_AS_GAME_WINDOW->port;
    DialogWin *dialog = (DialogWin *)THE_CHILD_AS_GAME_WINDOW->dialog;

    while (read_exactly(&shown_given, sizeof shown_given)) {
        fill_with_pattern(&map_window, sizeof map_window, 44);
        port->win = (void *)shown_given.surface;
        dialog->win = (void *)shown_given.window;
        child_window.rect.left = shown_given.frame[0];
        child_window.rect.top = shown_given.frame[1];
        child_window.rect.right = shown_given.frame[2];
        child_window.rect.bottom = shown_given.frame[3];
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        MapWin_ShowMap(&map_window, shown_given.shown[0], shown_given.shown[1],
                       shown_given.shown[2], shown_given.shown[3]);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* case:   the window of the map window's dialog and of its drawing port (32-bit each),
 *         the four edges of its frame, the first column and row the map window shows, the
 *         width and height of a square, and the column, row, width and height of the box
 *         of squares to show (16-bit each)
 * answer: how many calls were made on the system (one byte) and the calls, as for a
 *         system case */
static void run_ShowMapRegion_cases(void)
{
    struct {
        far_ref window;
        far_ref surface;
        i16 frame[4];
        i16 first_square[2];
        i16 square_size[2];
        i16 box[4];
    } __attribute__((packed)) region_given;
    GRPort *port = (GRPort *)THE_CHILD_AS_GAME_WINDOW->port;
    DialogWin *dialog = (DialogWin *)THE_CHILD_AS_GAME_WINDOW->dialog;

    while (read_exactly(&region_given, sizeof region_given)) {
        fill_with_pattern(&map_window, sizeof map_window, 44);
        port->win = (void *)region_given.surface;
        dialog->win = (void *)region_given.window;
        child_window.rect.left = region_given.frame[0];
        child_window.rect.top = region_given.frame[1];
        child_window.rect.right = region_given.frame[2];
        child_window.rect.bottom = region_given.frame[3];
        g_view_x0 = region_given.first_square[0];
        g_view_y0 = region_given.first_square[1];
        g_tile_w = region_given.square_size[0];
        g_tile_h = region_given.square_size[1];
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        ShowMapRegion(region_given.box[0], region_given.box[1], region_given.box[2],
                      region_given.box[3]);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

#define SILENT_RUNNER(routine) GIVING_NOTHING_RUNNER(routine)
#define ANSWERING_RUNNER(routine) GIVING_NUMBER_RUNNER(routine)
#define NUMBER_RUNNER(routine) GIVING_NOTHING_RUNNER(routine, given.numbers[0])
#define WINDOW_RUNNER(routine) GIVING_NOTHING_RUNNER(routine, THE_WINDOW)
#define WINDOW_NUMBER_RUNNER(routine) GIVING_NOTHING_RUNNER(routine, THE_WINDOW, given.numbers[0])
#define WINDOW_TITLE_RUNNER(routine) GIVING_NOTHING_RUNNER(routine, THE_WINDOW, given.title)
#define WINDOW_AREA_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, THE_WINDOW, given.has_area ? &given_area : 0)
#define WINDOW_ANSWERING_RUNNER(routine) GIVING_NUMBER_RUNNER(routine, THE_WINDOW)
#define SCREEN_ANSWERING_RUNNER(routine) GIVING_NUMBER_RUNNER(routine, THE_WINDOW)
#define CONTROL_RUNNER(routine) GIVING_NOTHING_RUNNER(routine, &control)
#define BUTTON_RUNNER(routine) GIVING_NOTHING_RUNNER(routine, &button)
#define MENU_ANSWERING_RUNNER(routine) GIVING_NUMBER_RUNNER(routine, &menu, given.numbers[0])
#define MENU_TWO_NUMBERS_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, &menu, given.numbers[0], given.numbers[1])
#define MENU_ITEM_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, &menu, given.long_number, (char)given.numbers[0])
#define LEFT_BUTTON_RUNNER(routine) \
    GIVING_NUMBER_RUNNER(routine, THE_WINDOW, (char)given.numbers[0], (char)given.numbers[1], \
                         (char)given.numbers[2])
#define RIGHT_BUTTON_RUNNER(routine) \
    GIVING_NOTHING_RUNNER(routine, THE_WINDOW, (char)given.numbers[0], given.numbers[1], \
                          given.numbers[2])
#define FONT_TEXT_RUNNER(routine) GIVING_NUMBER_RUNNER(routine, &font, given.title)
#define FONT_ANSWERING_RUNNER(routine) GIVING_NUMBER_RUNNER(routine, &font)
/* The routine's sum is kept to 16 bits, as the 1995 program's int keeps it. */
#define POPUP_ANSWERING_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_system_case()) \
            write_system_answer((i16)routine(&popup)); \
    }
#define POPUP_TEXT_ANSWERING_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_system_case()) \
            write_system_answer((i16)routine(&popup, given.title)); \
    }
#define LIST_RUNNER(routine) GIVING_NOTHING_RUNNER(routine, &list)


/* The routines that fill a popup run as scripts: a popup with an empty block is given up to
 * SCRIPT_STEPS things to show, one after the other, and what it and its block hold
 * afterwards is the answer. A place in the block travels as 32 bits: nought for none, else
 * the place with HELD_IN_THE_BLOCK set, which is how the port's block holds one. */
#define ARENA_BYTES 0x800
#define SCRIPT_STEPS 6
#define STEP_TEXT_BYTES 12
#define EXTRA_BUTTON_LIMIT 3
#define HELD_IN_THE_BLOCK 0x10000
#define POPUP_HEAP_KIND 9
/* The handle the heap group's stand-in for asking for memory gives. */
#define POPUP_HEAP_HANDLE 5

extern PopupItem *Popup_item(Popup *popup, char *text, int id);
extern PopupItem *Popup_find_item(Popup *popup, int id);
extern PopupLine *Popup_string(Popup *popup, char *text);
extern void Popup_set_title(Popup *popup, char *title);
extern void Popup_button(Popup *popup, char *label);
extern PopupEdit *Popup_edit(Popup *popup, char *label, char *text, int letter_limit);
extern void Popup_set_list(Popup *popup, int rows, int width);
extern void Popup_set_heap(Popup *popup, unsigned size);
extern void Popup_grey(Popup *popup, int id, int greyed);
extern void Popup_hilite(Popup *popup, int id, int hilited);
extern void Popup_set_check(Popup *popup, int id, int checked);
extern int Popup_get_check(Popup *popup, int id);
extern void Popup_set_active(Popup *popup, int id);
extern PopupItem *Popup_check(Popup *popup, char *text, int id, int checked);
extern PopupEdit *list_find_by_field6(Popup *popup, int index);
extern void clear_list_bit_1(Popup *popup);
extern void clear_list_bit_2(Popup *popup);

enum step_kind {
    NO_STEP,
    ADD_ITEM,
    FIND_ITEM,
    ADD_LINE,
    SET_TITLE,
    ADD_BUTTON,
    ADD_EDIT,
    SET_LIST,
    GREY_ITEM,
    HILITE_ITEM,
    CHECK_ITEM,
    ASK_CHECKED,
    CHOOSE_ITEM,
    ADD_CHECK,
    FIND_EDIT,
    UNGREY_ITEMS,
    UNHILITE_ITEMS
};

struct popup_step {
    i16 number;
    i16 second_number;
    unsigned char kind;
    unsigned char has_text;
    char text[STEP_TEXT_BYTES];
    char label[STEP_TEXT_BYTES];
};

/* case: what the system answers (32-bit), how much longer a text is for each letter, how
 *       much of the block is handed out and left, the popup's flags, item margin, item
 *       width, label width, box width, count of extra buttons and count of lines, items
 *       and boxes alike (16-bit each), then SCRIPT_STEPS steps: two numbers (16-bit each),
 *       the kind, whether a box is given text (one byte each), a text and a label */
struct popup_script {
    far_ref system_answer;
    i16 letter_width;
    u16 arena_used;
    u16 arena_avail;
    i16 flags;
    i16 item_margin;
    i16 item_width;
    i16 label_width;
    i16 edit_width;
    i16 extra_button_count;
    i16 counted_already;
    struct popup_step steps[SCRIPT_STEPS];
};

static char arena_block[ARENA_BYTES];

/* The game's bounded copy, as the C library's: `count` bytes are written, the letters of
 * `source` up to its ending and then zeros. */
__attribute__((weak)) char *STRNCPY(char *destination, const char *source, unsigned count)
{
    unsigned position = 0;

    for (; position < count && source[position] != 0; position++)
        destination[position] = source[position];
    for (; position < count; position++)
        destination[position] = 0;
    return destination;
}

static far_ref held_place(const void *pointer)
{
    if (pointer == 0)
        return 0;
    return (far_ref)((const char *)pointer - arena_block) | HELD_IN_THE_BLOCK;
}

/* Replaces the pointer in a field of the block by the place it points at. */
static void hold_place_in(void *pointer_field)
{
    void *pointer;
    far_ref held;

    __builtin_memcpy(&pointer, pointer_field, sizeof pointer);
    held = held_place(pointer);
    __builtin_memcpy(pointer_field, &held, sizeof held);
}

static void hold_places_in_the_block(void)
{
    PopupItem *item = popup.items;
    PopupLine *line = popup.lines;
    PopupEdit *edit = popup.edit_items;

    while (item != 0) {
        PopupItem *next = item->next;

        hold_place_in(&item->text);
        hold_place_in(&item->next);
        hold_place_in(&item->prev);
        item = next;
    }
    while (line != 0) {
        PopupLine *next = line->next;

        hold_place_in(&line->text);
        hold_place_in(&line->next);
        line = next;
    }
    while (edit != 0) {
        PopupEdit *next = edit->next;

        hold_place_in(&edit->label);
        hold_place_in(&edit->buf);
        hold_place_in(&edit->next);
        edit = next;
    }
}

static int read_popup_script(struct popup_script *script)
{
    if (!read_exactly(script, sizeof *script))
        return 0;
    __builtin_memset(&given, 0, sizeof given);
    given.system_answer = script->system_answer;
    width_of_a_letter = script->letter_width;
    __builtin_memset(arena_block, 0, sizeof arena_block);
    __builtin_memset(&popup, 0, sizeof popup);
    popup.font = &font;
    popup.arena.kind = POPUP_HEAP_KIND;
    popup.arena.owns_handle = 1;
    popup.arena.handle = POPUP_HEAP_HANDLE;
    popup.arena.ptr = arena_block;
    popup.arena.used = script->arena_used;
    popup.arena.size = script->arena_avail;
    popup.arena.avail = script->arena_avail;
    popup.flags = script->flags;
    popup.item_margin = script->item_margin;
    popup.item_w = script->item_width;
    popup.label_w = script->label_width;
    popup.edit_w = script->edit_width;
    popup.n_extra = script->extra_button_count;
    popup.n_lines = script->counted_already;
    popup.n_items = script->counted_already;
    popup.n_edits = script->counted_already;
    return 1;
}

/* What the step's routine gives: a place in the block, a number, or nought. */
static far_ref run_popup_step(struct popup_step *step)
{
    switch (step->kind) {
    case ADD_ITEM:
        return held_place(Popup_item(&popup, step->text, step->number));
    case FIND_ITEM:
        return held_place(Popup_find_item(&popup, step->number));
    case ADD_LINE:
        return held_place(Popup_string(&popup, step->text));
    case SET_TITLE:
        Popup_set_title(&popup, step->text);
        return 0;
    case ADD_BUTTON:
        Popup_button(&popup, step->label);
        return 0;
    case ADD_EDIT:
        return held_place(
            Popup_edit(&popup, step->label, step->has_text ? step->text : 0, step->number));
    case SET_LIST:
        Popup_set_list(&popup, step->number, step->second_number);
        return 0;
    case GREY_ITEM:
        Popup_grey(&popup, step->number, step->second_number);
        return 0;
    case HILITE_ITEM:
        Popup_hilite(&popup, step->number, step->second_number);
        return 0;
    case CHECK_ITEM:
        Popup_set_check(&popup, step->number, step->second_number);
        return 0;
    case ASK_CHECKED:
        return (far_ref)Popup_get_check(&popup, step->number);
    case CHOOSE_ITEM:
        Popup_set_active(&popup, step->number);
        return 0;
    case ADD_CHECK:
        return held_place(Popup_check(&popup, step->text, step->number, step->second_number));
    case FIND_EDIT:
        return held_place(list_find_by_field6(&popup, step->number));
    case UNGREY_ITEMS:
        clear_list_bit_1(&popup);
        return 0;
    case UNHILITE_ITEMS:
        clear_list_bit_2(&popup);
        return 0;
    default:
        return 0;
    }
}

static void write_place(const void *pointer)
{
    far_ref held = held_place(pointer);

    write_exactly(&held, sizeof held);
}

/* Writes the places of the popup's title, chosen item, first item, last item, first line,
 * first box and extra buttons' labels (32-bit each); its flags, counts of lines, boxes,
 * items and extra buttons, the list's width, height and rows, and the widths of items,
 * labels and boxes (16-bit each); how much of the block is handed out and left (16-bit
 * each); the block. */
static void write_scripted_popup(void)
{
    int button;

    write_place(popup.title);
    write_place(popup.sel_item);
    write_place(popup.items);
    write_place(popup.last_item);
    write_place(popup.lines);
    write_place(popup.edit_items);
    for (button = 0; button < EXTRA_BUTTON_LIMIT; button++)
        write_place(popup.extra_labels[button]);
    write_i16(popup.flags);
    write_i16(popup.n_lines);
    write_i16(popup.n_edits);
    write_i16(popup.n_items);
    write_i16(popup.n_extra);
    write_i16(popup.list_w);
    write_i16(popup.list_h);
    write_i16(popup.list_rows);
    write_i16(popup.item_w);
    write_i16(popup.label_w);
    write_i16(popup.edit_w);
    write_i16(popup.arena.used);
    write_i16(popup.arena.avail);
    hold_places_in_the_block();
    write_exactly(arena_block, sizeof arena_block);
}

/* answer: what each step gave (32-bit each), then the popup as write_scripted_popup writes
 *         it */
static void run_popup_script_cases(void)
{
    struct popup_script script;
    int step;

    while (read_popup_script(&script)) {
        for (step = 0; step < SCRIPT_STEPS; step++) {
            far_ref given_by_step = run_popup_step(&script.steps[step]);

            write_exactly(&given_by_step, sizeof given_by_step);
        }
        write_scripted_popup();
        width_of_a_letter = 0;
    }
}

/* Popup_StringPourCalculate */

#define POURED_LINE_SLOTS 64
/* What each slot holds before the routine runs: a text far into the block, and a number. */
#define STALE_TEXT_PLACE 0x7ff
#define STALE_NUMBER 0x5a5a

extern int Popup_StringPourCalculate(Popup *popup);

/* The C library's, as the game's own. */
__attribute__((weak)) char *STRCHR(const char *text, int wanted)
{
    for (;; text++) {
        if (*text == (char)wanted)
            return (char *)text;
        if (*text == 0)
            return 0;
    }
}

__attribute__((weak)) unsigned STRLEN(const char *text)
{
    return (unsigned)letters_of(text);
}

/* case: a script of lines, as for the scripts above; then the flags each line is given,
 *       in the order of the lines, the left and top of the popup's text and its width
 *       (16-bit each) */
struct pour_layout {
    i16 line_flags[SCRIPT_STEPS];
    i16 text_x;
    i16 text_y;
    i16 width;
};

static void fill_poured_slots(void)
{
    int slot;

    for (slot = 0; slot < POURED_LINE_SLOTS; slot++) {
        popup.line[slot] = arena_block + STALE_TEXT_PLACE;
        popup.len[slot] = STALE_NUMBER;
        popup.line_x[slot] = STALE_NUMBER;
        popup.line_y[slot] = STALE_NUMBER;
    }
}

static void flag_the_lines(const struct pour_layout *layout)
{
    PopupLine *line = popup.lines;
    int count = 0;

    for (; line != 0 && count < SCRIPT_STEPS; line = line->next, count++)
        line->flags = layout->line_flags[count];
}

/* Writes each slot's text as a place in the block (32-bit each), then each slot's length,
 * each slot's across and each slot's down (16-bit each). */
static void write_poured_slots(void)
{
    int slot;

    for (slot = 0; slot < POURED_LINE_SLOTS; slot++)
        write_place(popup.line[slot]);
    for (slot = 0; slot < POURED_LINE_SLOTS; slot++)
        write_i16(popup.len[slot]);
    for (slot = 0; slot < POURED_LINE_SLOTS; slot++)
        write_i16(popup.line_x[slot]);
    for (slot = 0; slot < POURED_LINE_SLOTS; slot++)
        write_i16(popup.line_y[slot]);
}

/* answer: the height given (16-bit), the slots as write_poured_slots writes them, how many
 *         calls on the system were made (one byte) and the first NOTED_CALLS of them, then
 *         the popup as write_scripted_popup writes it */
static void run_string_pour_calculate_cases(void)
{
    struct popup_script script;
    struct pour_layout layout;
    int step;

    while (read_popup_script(&script) && read_exactly(&layout, sizeof layout)) {
        for (step = 0; step < SCRIPT_STEPS; step++)
            run_popup_step(&script.steps[step]);
        flag_the_lines(&layout);
        popup.text_x = layout.text_x;
        popup.text_y = layout.text_y;
        popup.width = layout.width;
        fill_poured_slots();
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        write_i16(Popup_StringPourCalculate(&popup));
        write_poured_slots();
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
        write_scripted_popup();
        width_of_a_letter = 0;
    }
}

/* Popup_StringPourDraw
 * The popup's lines are laid out by Popup_StringPourCalculate first, and drawn on a port
 * whose surface is POURED_SURFACE. */

#define POURED_SURFACE 0x5c00

extern void Popup_StringPourDraw(Popup *popup);

/* case: a case of Popup_StringPourCalculate; then the text colour, the highlight colour,
 *       the left and top of the popup's box, and how many letters are added to the length
 *       of every line laid out (16-bit each) */
struct pour_drawing {
    i16 text_color;
    i16 hilite_color;
    i16 box_x;
    i16 box_y;
    i16 added_length;
};

static GRPort poured_port;

static void lengthen_poured_lines(int added_length)
{
    int slot;

    for (slot = 0; slot < POURED_LINE_SLOTS && popup.line[slot] != 0; slot++)
        popup.len[slot] += added_length;
}

/* answer: how many calls on the system the drawing made (one byte) and the first
 *         NOTED_CALLS of them, then the popup as write_scripted_popup writes it */
static void run_string_pour_draw_cases(void)
{
    struct popup_script script;
    struct pour_layout layout;
    struct pour_drawing drawing;
    int step;

    while (read_popup_script(&script) && read_exactly(&layout, sizeof layout)
           && read_exactly(&drawing, sizeof drawing)) {
        for (step = 0; step < SCRIPT_STEPS; step++)
            run_popup_step(&script.steps[step]);
        flag_the_lines(&layout);
        popup.text_x = layout.text_x;
        popup.text_y = layout.text_y;
        popup.width = layout.width;
        fill_poured_slots();
        Popup_StringPourCalculate(&popup);
        lengthen_poured_lines(drawing.added_length);
        popup.text_color = drawing.text_color;
        popup.hilite_color = drawing.hilite_color;
        popup.box_x = drawing.box_x;
        popup.box_y = drawing.box_y;
        __builtin_memset(&poured_port, 0, sizeof poured_port);
        poured_port.win = (void *)POURED_SURFACE;
        popup.win = &poured_port;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        Popup_StringPourDraw(&popup);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
        write_scripted_popup();
        width_of_a_letter = 0;
    }
}

/* Popup_sprite
 * The block holds UNWRITTEN_BLOCK_BYTE where nothing has been put. The oracle's int is 32
 * bits, so the picture records it lays out are longer than the game's GAME_PICTURE_BYTES. The answer gives the block as the game lays it out: every
 * record in the game's layout, and every place moved down by what the records before it
 * took more.
 * case:   what the system answers (32-bit), how much longer a text is for each letter, how
 *         much of the block is handed out and left, the popup's gap, its pictures' width and
 *         count (16-bit each), how many pictures to add (16-bit), then PICTURE_STEPS
 *         pictures: the sprite (32-bit), the id (16-bit), whether there is a text (16-bit)
 *         and the text
 * answer: the place of each picture added (32-bit each), the places of the first and the
 *         chosen picture (32-bit each), the pictures' width and count, how much of the
 *         block is handed out and left (16-bit each), the block */
#define PICTURE_STEPS 4
#define GAME_PICTURE_BYTES 0x1c
/* What the block holds where nothing has been put. */
#define UNWRITTEN_BLOCK_BYTE 0x5a

struct oracle_picture {
    int id;
    int flags;
    char *text;
    RECT area;
    Sprite *sprite;
    struct oracle_picture *next;
    struct oracle_picture *previous;
};

#define LONGER_RECORD_BYTES ((int)sizeof(struct oracle_picture) - GAME_PICTURE_BYTES)

extern struct oracle_picture *Popup_sprite(Popup *popup, Sprite *sprite, int id, char *text);

struct picture_step {
    far_ref sprite;
    i16 id;
    i16 has_text;
    char text[STEP_TEXT_BYTES];
} __attribute__((packed));

struct picture_case {
    far_ref system_answer;
    i16 letter_width;
    u16 arena_used;
    u16 arena_avail;
    i16 gap;
    i16 picture_width;
    i16 picture_count;
    i16 pictures_added;
    struct picture_step steps[PICTURE_STEPS];
} __attribute__((packed));

static struct oracle_picture *pictures_added[PICTURE_STEPS];
static int picture_records;
static char game_arena_block[ARENA_BYTES];

static int game_offset(const char *pointer)
{
    int offset = (int)(pointer - arena_block);
    int record;

    for (record = 0; record < picture_records; record++)
        if ((const char *)pictures_added[record] < pointer)
            offset -= LONGER_RECORD_BYTES;
    return offset;
}

static far_ref game_place(const void *pointer)
{
    if (pointer == 0)
        return 0;
    return (far_ref)game_offset(pointer) | HELD_IN_THE_BLOCK;
}

static int is_in_a_picture_record(const char *byte)
{
    int record;

    for (record = 0; record < picture_records; record++) {
        const char *start = (const char *)pictures_added[record];

        if (byte >= start && byte < start + sizeof(struct oracle_picture))
            return 1;
    }
    return 0;
}

static void put_game_bytes(int offset, const void *bytes, int count)
{
    __builtin_memcpy(game_arena_block + offset, bytes, count);
}

static void put_game_place(int offset, const void *pointer)
{
    far_ref place = game_place(pointer);

    put_game_bytes(offset, &place, sizeof place);
}

static void lay_out_as_the_game(void)
{
    int byte;
    int record;

    __builtin_memset(game_arena_block, UNWRITTEN_BLOCK_BYTE, sizeof game_arena_block);
    for (byte = 0; byte < ARENA_BYTES; byte++)
        if (!is_in_a_picture_record(arena_block + byte))
            game_arena_block[game_offset(arena_block + byte)] = arena_block[byte];
    for (record = 0; record < picture_records; record++) {
        struct oracle_picture *picture = pictures_added[record];
        int start = game_offset((const char *)picture);
        i16 id = (i16)picture->id;
        i16 flags = (i16)picture->flags;

        put_game_bytes(start, &id, sizeof id);
        put_game_bytes(start + 2, &flags, sizeof flags);
        put_game_place(start + 4, picture->text);
        put_game_bytes(start + 8, &picture->area, sizeof picture->area);
        put_game_bytes(start + 0x10, &picture->sprite, sizeof picture->sprite);
        put_game_place(start + 0x14, picture->next);
        put_game_place(start + 0x18, picture->previous);
    }
}

static void run_Popup_sprite_cases(void)
{
    struct picture_case picture_case;
    int step;

    while (read_exactly(&picture_case, sizeof picture_case)) {
        __builtin_memset(&given, 0, sizeof given);
        given.system_answer = picture_case.system_answer;
        width_of_a_letter = picture_case.letter_width;
        __builtin_memset(arena_block, UNWRITTEN_BLOCK_BYTE, sizeof arena_block);
        __builtin_memset(&popup, 0, sizeof popup);
        popup.font = &font;
        popup.arena.kind = POPUP_HEAP_KIND;
        popup.arena.owns_handle = 1;
        popup.arena.handle = POPUP_HEAP_HANDLE;
        popup.arena.ptr = arena_block;
        popup.arena.used = picture_case.arena_used;
        popup.arena.size = picture_case.arena_avail;
        popup.arena.avail = picture_case.arena_avail;
        popup.gap_x = picture_case.gap;
        popup.sprite_w = picture_case.picture_width;
        popup.n_sprites = picture_case.picture_count;
        picture_records = 0;
        for (step = 0; step < picture_case.pictures_added; step++) {
            struct picture_step *added = &picture_case.steps[step];

            pictures_added[picture_records++] =
                Popup_sprite(&popup, (Sprite *)added->sprite, added->id,
                             added->has_text ? added->text : 0);
        }
        for (step = 0; step < picture_records; step++) {
            far_ref place = game_place(pictures_added[step]);

            write_exactly(&place, sizeof place);
        }
        for (; step < PICTURE_STEPS; step++) {
            far_ref nothing = 0;

            write_exactly(&nothing, sizeof nothing);
        }
        lay_out_as_the_game();
        {
            far_ref first = game_place(popup.sprites);
            far_ref chosen = game_place(popup.first_sprite);

            write_exactly(&first, sizeof first);
            write_exactly(&chosen, sizeof chosen);
        }
        write_i16(popup.sprite_w);
        write_i16(popup.n_sprites);
        write_i16((i16)(popup.arena.used - picture_records * LONGER_RECORD_BYTES));
        write_i16((i16)(popup.arena.avail + picture_records * LONGER_RECORD_BYTES));
        write_exactly(game_arena_block, sizeof game_arena_block);
        width_of_a_letter = 0;
    }
}

/* Popup_make_window
 * case: a script of the popup's contents, as for the scripts above; then whether the popup
 *       has a window already and whether popups open over the backdrop rather than the main
 *       window (16-bit each), the system's window of the one they open over (32-bit), the
 *       popup window's left, top, width and height and the desktop's left, top, right and
 *       bottom (16-bit each)
 * answer: what the routine gives, whether the popup has a window, whether the window calls
 *         key_click after a key and port_update to lay it out (16-bit each), the system's
 *         window of the popup's window (32-bit), how many calls on the system were made
 *         (one byte) and the calls */
extern int Popup_make_window(Popup *popup);

/* The popup's own repaint, which the window keeps without calling. */
__attribute__((weak)) void port_update(void) {}

struct window_layout {
    i16 has_window;
    i16 over_the_backdrop;
    far_ref owner_window;
    i16 left;
    i16 top;
    i16 width;
    i16 height;
    i16 desktop[4];
} __attribute__((packed));

static GameWin window_had_already;
static EventWin backdrop_for_popups;

static void set_up_popup_window(const struct window_layout *layout)
{
    popup.win = layout->has_window ? &window_had_already : 0;
    popup.win_x = layout->left;
    popup.win_y = layout->top;
    popup.win_w = layout->width;
    popup.win_h = layout->height;
    if (layout->over_the_backdrop) {
        __builtin_memset(&backdrop_for_popups, 0, sizeof backdrop_for_popups);
        ((Screen *)&backdrop_for_popups)->win = (void *)layout->owner_window;
        g_backdrop_win = &backdrop_for_popups;
        g_popup_owner = &backdrop_for_popups;
    } else {
        __builtin_memset(&g_main_win, 0, sizeof g_main_win);
        ((Screen *)&g_main_win)->win = (void *)layout->owner_window;
        g_backdrop_win = 0;
        g_popup_owner = (EventWin *)&g_main_win;
    }
    given.desktop[0] = layout->desktop[0];
    given.desktop[1] = layout->desktop[1];
    given.desktop[2] = layout->desktop[2];
    given.desktop[3] = layout->desktop[3];
}

static void write_popup_window(void)
{
    GameWin *window = popup.win;
    int is_made = window != 0 && window != &window_had_already;
    EventTable *table = is_made ? (EventTable *)((char *)window + PORT_EVENT_TABLE) : 0;
    far_ref system_window =
        is_made ? (far_ref)((Screen *)((char *)window + PORT_DIALOG_BASE))->win : 0;

    write_i16(window != 0);
    write_i16(is_made && table->on_keydown_after == (void *)key_click);
    write_i16(is_made && window->relayout == (void *)port_update);
    write_exactly(&system_window, sizeof system_window);
}

static void run_make_window_cases(void)
{
    struct popup_script script;
    struct window_layout layout;
    int step;

    while (read_popup_script(&script) && read_exactly(&layout, sizeof layout)) {
        for (step = 0; step < SCRIPT_STEPS; step++)
            run_popup_step(&script.steps[step]);
        set_up_popup_window(&layout);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        write_i16(Popup_make_window(&popup));
        write_popup_window();
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
        popup.win = 0;
        width_of_a_letter = 0;
    }
}

/* Popup_compute_size
 * case: a script of the popup's contents, as for the scripts above; then its width,
 *       columns, list height, row height, padding down and across, gaps down and across,
 *       least height, the place asked for and its origin (across, then down, each), the
 *       figure, tribe and nation it speaks for, the player's nation, the tribe's anger
 *       with the player, the desktop's left, top, right and bottom, how many pictures it is
 *       given, and for each of PICTURE_SLOTS pictures the game's icon it shows, whether it
 *       has a text, and the icon's width and height (16-bit each)
 * Each slot of the lines laid out holds a stale text first.
 * answer: what the routine gives, then the popup's measures as write_sized_popup writes
 *         them, how many calls on the system were made (one byte) and the calls.
 * The frames' portraits and tiles are FRAME_PICTURE_WIDTH and FRAME_PICTURE_HEIGHT of their
 * resource. */
extern int Popup_compute_size(Popup *popup);

/* As Sprite_Init's stand-in below reads them. */
static int (*picture_width_of)(int resource);
static int (*picture_height_of)(int resource);

#define PICTURE_SLOTS 3
#define FIGURE_FRAMES 6
#define NATION_FRAMES 4
/* The texts a picture may have, by number: none, then texts with the marks that change the
 * colour of what follows and end the text. */
static const char *const picture_texts[] = { 0, "pic", "{hi}lo", "ab|cd", "{x", "q}{r}s" };

struct sized_picture {
    i16 icon;
    i16 text;
    i16 width;
    i16 height;
};

struct size_layout {
    i16 width;
    i16 columns;
    i16 list_height;
    i16 row_height;
    i16 padding_down;
    i16 padding_across;
    i16 gap_down;
    i16 gap_across;
    i16 least_height;
    i16 asked_left;
    i16 asked_top;
    i16 origin_left;
    i16 origin_top;
    i16 figure;
    i16 tribe;
    i16 nation;
    i16 player_nation;
    i16 anger;
    i16 desktop[4];
    i16 picture_count;
    struct sized_picture pictures[PICTURE_SLOTS];
};

static const int figure_frame_tops[FIGURE_FRAMES] = { -171, -189, -188, -206, -132, -147 };
static const int nation_frame_tops[NATION_FRAMES] = { -138, -188, -143, -137 };
static char *const own_button_labels[3] = { "~OK", "~Help", "~Cancel" };

static int frame_picture_width(int resource) { return 0x20 + resource % 0x41; }
static int frame_picture_height(int resource) { return (resource * 37) % 0x180; }

/* The game's palette's colours, loaded from a colour resource: noted with the resource and
 * whether the table is the game's palette. */
__attribute__((weak)) void CTable_Init(CTable *table, int resource)
{
    struct noted_call *note = note_call(LOAD_GAME_PALETTE, 0);

    note->numbers[0] = resource;
    note->numbers[1] = table == &g_game_palette;
}

/* The tops of the frames' texts and the labels of a popup's own buttons, as the game's
 * data has them. */
static void set_the_popup_tables(void)
{
    int place;

    for (place = 0; place < FIGURE_FRAMES; place++)
        g_frame_top_text[place] = figure_frame_tops[place];
    for (place = 0; place < NATION_FRAMES; place++)
        g_frame_top_sel[place] = nation_frame_tops[place];
    for (place = 0; place < 3; place++)
        g_popup_label[place] = own_button_labels[place];
}

static void set_up_sized_popup(const struct size_layout *layout)
{
    int place;

    set_the_popup_tables();
    for (place = 0; place < layout->picture_count && place < PICTURE_SLOTS; place++) {
        const struct sized_picture *picture = &layout->pictures[place];
        Sprite *sprite = &g_icon_sprites[picture->icon];

        __builtin_memset(sprite, 0, sizeof *sprite);
        sprite->bounds.right = sprite->area.right = picture->width;
        sprite->bounds.bottom = sprite->area.bottom = picture->height;
        Popup_sprite(&popup, sprite, place, (char *)picture_texts[picture->text]);
    }
    popup.width = layout->width;
    popup.cols = layout->columns;
    popup.list_h = layout->list_height;
    popup.row_h = layout->row_height;
    popup.pad_y = layout->padding_down;
    popup.pad_x = layout->padding_across;
    popup.gap_y = layout->gap_down;
    popup.gap_x = layout->gap_across;
    popup.min_height = layout->least_height;
    popup.req_x = layout->asked_left;
    popup.req_y = layout->asked_top;
    popup.org_x = layout->origin_left;
    popup.org_y = layout->origin_top;
    g_popup_dude = layout->figure;
    g_popup_tribe = layout->tribe;
    g_popup_nation = layout->nation;
    g_game.player_nation = layout->player_nation;
    if (layout->tribe >= 0 && layout->tribe < 8 && layout->player_nation >= 0
        && layout->player_nation < EUROPEAN_NATION_COUNT)
        g_tribes[layout->tribe].anger[layout->player_nation] = layout->anger;
    given.desktop[0] = layout->desktop[0];
    given.desktop[1] = layout->desktop[1];
    given.desktop[2] = layout->desktop[2];
    given.desktop[3] = layout->desktop[3];
}

static void write_bounds(const Sprite *sprite)
{
    write_i16(sprite->bounds.left);
    write_i16(sprite->bounds.top);
    write_i16(sprite->bounds.right);
    write_i16(sprite->bounds.bottom);
}

/* Writes the popup's count of boxes, its place, box size, the places of its text, items,
 * boxes and pictures, its widths, how its pictures' row wraps and how tall it is, its
 * count of buttons, their width and top, its window's place and size, its box's place in
 * the window and whether it is framed (16-bit each); each button slot's command and across
 * (16-bit each); the places of its first box and of its first line as laid out (32-bit
 * each); the bounds of its portrait and its tile (16-bit each). */
static void write_sized_popup(void)
{
    int slot;
    const i16 measures[] = {
        popup.n_edits, popup.pos_x, popup.pos_y, popup.box_w, popup.box_h,
        popup.text_x, popup.text_y, popup.item_x, popup.item_y, popup.edit_x, popup.edit_y,
        popup.sprite_x, popup.sprite_y, popup.width, popup.item_w, popup.edit_w,
        popup.sprite_wraps, popup.sprites_h, popup.n_buttons, popup.button_w, popup.button_y,
        popup.win_x, popup.win_y, popup.win_w, popup.win_h, popup.box_x, popup.box_y,
        popup.framed,
    };

    for (slot = 0; slot < (int)(sizeof measures / sizeof measures[0]); slot++)
        write_i16(measures[slot]);
    for (slot = 0; slot < 6; slot++) {
        write_i16(popup.btn[slot].cmd);
        write_i16(popup.btn[slot].x);
    }
    write_place(popup.edit_items);
    write_place(popup.line[0]);
    write_bounds(&popup.portrait);
    write_bounds(&popup.tile);
}

static void run_compute_size_cases(void)
{
    struct popup_script script;
    struct size_layout layout;
    int step;

    picture_width_of = frame_picture_width;
    picture_height_of = frame_picture_height;
    while (read_popup_script(&script) && read_exactly(&layout, sizeof layout)) {
        for (step = 0; step < SCRIPT_STEPS; step++)
            run_popup_step(&script.steps[step]);
        set_up_sized_popup(&layout);
        fill_poured_slots();
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        write_i16(Popup_compute_size(&popup));
        write_sized_popup();
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
        width_of_a_letter = 0;
    }
    picture_width_of = 0;
    picture_height_of = 0;
}


/* Popup_set_heap
 * case:   how much of the popup's block is handed out, how large it is, how much is left
 *         and the size asked for (16-bit each); whether the popup owns its block, has one
 *         and has it locked, and a byte left unread
 * answer: what the heap is for, whether it owns its block, has one and has it locked (one
 *         byte each); how much is handed out, how large it is and how much is left */
static void run_Popup_set_heap_cases(void)
{
    struct {
        u16 used;
        u16 size;
        u16 avail;
        u16 size_asked;
        unsigned char owns_block;
        unsigned char has_block;
        unsigned char is_locked;
        unsigned char unread;
    } heap_case;

    while (read_exactly(&heap_case, sizeof heap_case)) {
        __builtin_memset(&popup, 0, sizeof popup);
        popup.arena.owns_handle = (char)heap_case.owns_block;
        popup.arena.handle = heap_case.has_block ? POPUP_HEAP_HANDLE : 0;
        popup.arena.ptr = heap_case.is_locked ? arena_block : 0;
        popup.arena.used = heap_case.used;
        popup.arena.size = heap_case.size;
        popup.arena.avail = heap_case.avail;
        Popup_set_heap(&popup, heap_case.size_asked);
        write_exactly(&popup.arena.kind, 1);
        write_truth(popup.arena.owns_handle);
        write_truth(popup.arena.handle);
        write_truth(popup.arena.ptr != 0);
        write_i16(popup.arena.used);
        write_i16(popup.arena.size);
        write_i16(popup.arena.avail);
    }
}


/* What is drawn on a port is noted, not drawn. */
__attribute__((weak)) unsigned char TextColor(unsigned char colour)
{
    note_call(SET_TEXT_COLOR, 0)->numbers[0] = colour;
    return 0;
}

/* Noted for the port's surface: where, and how aligned; the text's first letters; and as
 * the 32-bit number the font's handle below a sum over all the text's bytes, each times
 * its place counted from one. */
__attribute__((weak)) void GRPort_String(GRPort *port, unsigned *font_given, const char *text,
                                         int x, int y, int align)
{
    struct noted_call *note = note_call(DRAW_TEXT, port->win);
    unsigned short sum = 0;
    int position;

    for (position = 0; text[position] != 0; position++)
        sum = (unsigned short)(sum + (unsigned char)text[position] * (position + 1));
    note->numbers[0] = x;
    note->numbers[1] = y;
    note->numbers[2] = align;
    note->long_number = ((far_ref)sum << 16) | (unsigned short)((Font *)font_given)->hfont;
    note_text(note, text);
}

__attribute__((weak)) void GRPort_FillColor(GRPort *port, RECT *area, int color)
{
    struct noted_call *note = note_call(FILL_AREA, port->win);

    note->numbers[0] = color;
    note_area(note, area);
}

/* Noted for the port's surface, with the line's two ends as an area's corners. */
__attribute__((weak)) void GRPort_DrawLine(GRPort *port, short x1, short y1, short x2, short y2)
{
    struct noted_call *note = note_call(DRAW_LINE, port->win);

    note->has_area = 1;
    note->edges[0] = x1;
    note->edges[1] = y1;
    note->edges[2] = x2;
    note->edges[3] = y2;
}

/* The fonts the routines checked here write with. */
__attribute__((weak)) Font g_font_small;
__attribute__((weak)) Font g_heading_font;
__attribute__((weak)) Font g_report_font;
__attribute__((weak)) Font g_info_font_small;
__attribute__((weak)) Font g_info_font_large;
__attribute__((weak)) Font g_font_tiny;
__attribute__((weak)) Font g_report_font_small;
__attribute__((weak)) Font g_title_font;
__attribute__((weak)) Font g_number_font;

static i16 music_time_known;
static i16 music_minutes;
static i16 music_seconds;

__attribute__((weak)) int MSGetCDInfo(int *minutes, int *seconds, int *tracks)
{
    (void)tracks;
    if (!music_time_known)
        return 0;
    *minutes = music_minutes;
    *seconds = music_seconds;
    return 1;
}

#define STORED_TEXTS 64
#define BYTES_PER_STORED_TEXT 3
#define LETTERS 26

/* Text number n is two letters, a capital that goes round the alphabet with n and a small
 * one that counts the rounds. */
static void store_two_letter_texts(void)
{
    static char pool[STORED_TEXTS * BYTES_PER_STORED_TEXT];
    int number;

    for (number = 0; number < STORED_TEXTS; number++) {
        pool[number * BYTES_PER_STORED_TEXT] = (char)('A' + number % LETTERS);
        pool[number * BYTES_PER_STORED_TEXT + 1] = (char)('a' + number / LETTERS);
        pool[number * BYTES_PER_STORED_TEXT + 2] = 0;
    }
    g_text_pool.ptr = pool;
    g_text_count = STORED_TEXTS;
}

#define DRAWN_NUMBERS 6
#define MORE_DRAWN_NUMBERS 10
#define ROW_PICTURES 0x84
#define TERRAIN_PICTURES 0xbe
#define EDGE_PICTURES 0x10
#define GROUND_PICTURES 0x1b
#define OVERLAY_PICTURES 0x2c
#define FIRST_TERRAIN_PICTURE 0x1000
#define FIRST_EDGE_PICTURE 0x2000
#define FIRST_GROUND_PICTURE 0x3000
#define FIRST_OVERLAY_PICTURE 0x4000
#define SITE_PLANE_COLUMNS 3
#define SITE_PLANE_BYTES 9
#define SQUARE_OVERLAYS 4
#define SQUARE_SEAMS_START 2
#define SEAM_BYTES 8

/* A window that is drawn on is SCREEN_OBJECT_BYTES bytes, more than any takes, holding
 * UNTOUCHED_BYTE wherever a case puts nothing. Row picture p is 6 and p's remainder by 7
 * wide, and is noted by its number. The small font has the case's handle, and
 * the heading font, the report font, the two fonts for lines about a square (the small
 * one first), the tiny font and the small report font the handles after it. Power 2 is
 * current beforehand.
 * case:   the window object's window and the surface of its port (32-bit each); the port's
 *         width; the four edges of the window's inside; DRAWN_NUMBERS numbers for the
 *         routine, said at each runner; the font's handle and height; the colour boxes
 *         are filled with; what the system says a text's length is, and how much more for
 *         each letter; whether the music's time is known, and its minutes and seconds;
 *         MORE_DRAWN_NUMBERS more numbers for the routine (16-bit unless said)
 * answer: the power that is current and two numbers said at each runner, nought where
 *         none is (16-bit each); how many calls were made on the system (one byte) and the
 *         calls */
struct drawn_case {
    far_ref window;
    far_ref surface;
    i16 port_width;
    i16 inside[4];
    i16 numbers[DRAWN_NUMBERS];
    i16 font_handle;
    i16 font_height;
    i16 fill_color;
    i16 text_length;
    i16 letter_width;
    i16 time_known;
    i16 minutes;
    i16 seconds;
    i16 more[MORE_DRAWN_NUMBERS];
} __attribute__((packed));

static struct drawn_case drawn;
static i16 drawn_result;
static i16 second_drawn_result;
static char drawn_window[SCREEN_OBJECT_BYTES];

static void number_the_row_pictures(void)
{
    int picture;

    for (picture = 0; picture < ROW_PICTURES; picture++) {
        __builtin_memset(&g_icon_sprites[picture], 0, sizeof g_icon_sprites[picture]);
        g_icon_sprites[picture].bounds.left = picture;
        g_icon_sprites[picture].area.right = 6 + picture % 7;
        g_icon_sprites[picture].area.bottom = 10;
    }
}

/* Where the group that stands in for a copy between ports tells of each copy. */
extern void (*copy_to_port_listener)(GRPort *from, GRPort *onto, RECT *source,
                                     RECT *destination);

/* Noted as two calls: the surface copied from with the area copied, then the surface
 * copied onto with the area it is copied to. */
static GRPort *last_copied_from;

static void note_copy_to_port(GRPort *from, GRPort *onto, RECT *source, RECT *destination)
{
    last_copied_from = from;
    note_area(note_call(COPY_FROM_PORT, from->win), source);
    note_area(note_call(COPY_ONTO_PORT, onto->win), destination);
}

__attribute__((weak)) void SetGlobalSpriteScale(int numerator, int denominator)
{
    struct noted_call *note = note_call(SET_SPRITE_SCALE, 0);

    note->numbers[0] = numerator;
    note->numbers[1] = denominator;
}

static void run_drawn_cases(void (*draw)(void))
{
    ColChild *child = (ColChild *)drawn_window;
    GRPort *port = (GRPort *)drawn_window;

    store_two_letter_texts();
    copy_to_port_listener = note_copy_to_port;
    while (read_exactly(&drawn, sizeof drawn)) {
        __builtin_memset(drawn_window, UNTOUCHED_BYTE, sizeof drawn_window);
        child->rect.left = drawn.inside[0];
        child->rect.top = drawn.inside[1];
        child->rect.right = drawn.inside[2];
        child->rect.bottom = drawn.inside[3];
        port->win = (void *)drawn.surface;
        port->w = drawn.port_width;
        ((DialogWin *)(drawn_window + PORT_DIALOG_BASE))->win = (void *)drawn.window;
        g_font_small.hfont = drawn.font_handle;
        g_font_small.height = drawn.font_height;
        g_heading_font.hfont = drawn.font_handle + 1;
        g_heading_font.height = drawn.font_height;
        g_report_font.hfont = drawn.font_handle + 2;
        g_report_font.height = drawn.font_height;
        g_info_font_small.hfont = drawn.font_handle + 3;
        g_info_font_small.height = drawn.font_height;
        g_info_font_large.hfont = drawn.font_handle + 4;
        g_info_font_large.height = drawn.font_height;
        g_font_tiny.hfont = drawn.font_handle + 5;
        g_font_tiny.height = drawn.font_height;
        g_report_font_small.hfont = drawn.font_handle + 6;
        g_report_font_small.height = drawn.font_height;
        g_title_font.hfont = drawn.font_handle + 7;
        g_title_font.height = drawn.font_height;
        g_number_font.hfont = drawn.font_handle + 8;
        g_number_font.height = drawn.font_height;
        g_draw_color = (unsigned char)drawn.fill_color;
        given.system_answer = (far_ref)drawn.text_length;
        width_of_a_letter = drawn.letter_width;
        music_time_known = drawn.time_known;
        music_minutes = drawn.minutes;
        music_seconds = drawn.seconds;
        set_europe(2);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        drawn_result = 0;
        second_drawn_result = 0;
        number_the_row_pictures();
        draw();
        write_i16(g_cur_nation);
        write_i16(drawn_result);
        write_i16(second_drawn_result);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    copy_to_port_listener = 0;
    width_of_a_letter = 0;
}

/* The text is read after the case, FANCY_TEXT_BYTES of it, ended by its first nought. The
 * area is the case's inside.
 * numbers: which of the game's fonts wrapped text is measured in, in the order the game
 *          keeps them; whether the text is written; whether draw_wrapped_text writes it. */
#define FANCY_TEXT_BYTES 64

__attribute__((weak)) void *g_wrap_font;

/* The game's fonts, in the order the game keeps them. */
static Font *const wrap_fonts[] = {
    &g_title_font, &g_report_font_small, &g_font_tiny, &g_info_font_small,
    &g_info_font_large, &g_number_font, &g_font_small, &g_heading_font, &g_report_font,
};

static void draw_ParseFancyTextAndShow(void)
{
    char text[FANCY_TEXT_BYTES];
    RECT area;

    read_exactly(text, sizeof text);
    area.left = drawn.inside[0];
    area.top = drawn.inside[1];
    area.right = drawn.inside[2];
    area.bottom = drawn.inside[3];
    g_wrap_font = wrap_fonts[drawn.numbers[0]];
    if (drawn.numbers[2] != 0)
        draw_wrapped_text(drawn_window, &area, text);
    else
        drawn_result =
            ParseFancyTextAndShow((GRPort *)drawn_window, &area, text, drawn.numbers[1]);
    g_wrap_font = 0;
}
static void run_ParseFancyTextAndShow_cases(void)
{
    run_drawn_cases(draw_ParseFancyTextAndShow);
}
/* As ParseFancyTextAndShow's, with numbers[2] not nought. */
static void run_draw_wrapped_text_cases(void) { run_drawn_cases(draw_ParseFancyTextAndShow); }

/* DoFancyText: the file's lines are served as the text_lines group serves them, and the
 * other calls on files are the files group's stand-ins. The area is the case's inside; the
 * text is measured in the font numbers[0] names, as for ParseFancyTextAndShow.
 * more after the case: what the system answers each call on files (32-bit); the file's
 * name and the tag looked for (FANCY_NAME_BYTES each, ended by a nought); the
 * SCRIPTED_TEXT_LINES lines as the text_lines group's cases give them
 * answer before the drawn answer: the calls on files as the files group notes them, then
 * the reads asked, the handle and the most the line reader was last given (16-bit each) */
#define FANCY_NAME_BYTES 16
#define SCRIPTED_TEXT_LINES 6
#define SCRIPTED_TEXT_LINE_BYTES (2 + 0x100)

extern void DoFancyText(void *window, char *name, char *tag, void *area);
extern void serve_text_lines(const void *lines);
extern void write_text_line_reads(void);

static void draw_DoFancyText(void)
{
    struct {
        i32 file_answer;
        char name[FANCY_NAME_BYTES];
        char tag[FANCY_NAME_BYTES];
        unsigned char lines[SCRIPTED_TEXT_LINES][SCRIPTED_TEXT_LINE_BYTES];
    } __attribute__((packed)) fancy_given;
    RECT area;

    read_exactly(&fancy_given, sizeof fancy_given);
    area.left = drawn.inside[0];
    area.top = drawn.inside[1];
    area.right = drawn.inside[2];
    area.bottom = drawn.inside[3];
    g_wrap_font = wrap_fonts[drawn.numbers[0]];
    answer_file_calls_with(fancy_given.file_answer);
    serve_text_lines(fancy_given.lines);
    DoFancyText(drawn_window, fancy_given.name, fancy_given.tag, &area);
    g_wrap_font = 0;
    write_file_calls_noted();
    write_text_line_reads();
}
static void run_DoFancyText_cases(void) { run_drawn_cases(draw_DoFancyText); }

/* draw_text_resource
 * The texts of FANCY_TEXTS are served by name; the area is the case's inside.
 * numbers: which of the game's fonts, as for ParseFancyTextAndShow; which of
 *          fancy_text_names is drawn. */
#define FANCY_TEXTS                                                                            \
    "FANCY\0Plain words\0"                                                                     \
    "PEDIA_LONG\0A {highlighted} word} and \371an indent^ then a line that wraps\0"            \
    "EMPTY\0\0"                                                                                \
    "\0"
static const char *const fancy_text_names[] = { "FANCY", "PEDIA_LONG", "EMPTY" };
extern void serve_named_texts(const char *texts);

static void draw_draw_text_resource(void)
{
    char name[0x20];
    RECT area;

    __builtin_strcpy(name, fancy_text_names[drawn.numbers[1]]);
    area.left = drawn.inside[0];
    area.top = drawn.inside[1];
    area.right = drawn.inside[2];
    area.bottom = drawn.inside[3];
    g_wrap_font = wrap_fonts[drawn.numbers[0]];
    serve_named_texts(FANCY_TEXTS);
    draw_text_resource(drawn_window, name, &area);
    serve_named_texts(0);
    g_wrap_font = 0;
}
static void run_draw_text_resource_cases(void) { run_drawn_cases(draw_draw_text_resource); }

/* numbers: the count, where it is written, across and down, its colour, and whether it is
 * written on a box. The font is the small one. */
static void draw_PutLabel(void)
{
    PutLabel((GRPort *)drawn_window, &g_font_small, drawn.numbers[0], drawn.numbers[1],
             drawn.numbers[2], drawn.numbers[3], drawn.numbers[4]);
}
static void run_PutLabel_cases(void) { run_drawn_cases(draw_PutLabel); }

/* numbers: the track being played. */
static void draw_CDControlWin_DrawTrack(void)
{
    ((CDControlWin *)drawn_window)->track = drawn.numbers[0];
    CDControlWin_DrawTrack((CDControlWin *)drawn_window);
}
static void run_CDControlWin_DrawTrack_cases(void) { run_drawn_cases(draw_CDControlWin_DrawTrack); }

static void draw_CDControlWin_DrawTime(void) { CDControlWin_DrawTime((CDControlWin *)drawn_window); }
static void run_CDControlWin_DrawTime_cases(void) { run_drawn_cases(draw_CDControlWin_DrawTime); }

/* The system pauses the disc, goes on with it, and opens and closes its tray: noted. */
__attribute__((weak)) void MSPauseCD(void) { note_call(PAUSE_CD, 0); }
__attribute__((weak)) void MSUnPauseCD(void) { note_call(UNPAUSE_CD, 0); }
__attribute__((weak)) void MSOpenCDTray(void) { note_call(OPEN_CD_TRAY, 0); }
__attribute__((weak)) void MSCloseCDTray(void) { note_call(CLOSE_CD_TRAY, 0); }

/* CDControlWin_ButtonProc, on the music window whose event is being handled, or on none
 * where numbers[5] is nought.
 * numbers: the button; the window's track, and whether it is paused, stopped and works the
 *          tray open (one each); whether the window's event is being handled; the disc's
 *          tracks are more[0].
 * answer, before the drawn answer (16-bit each): whether the window is paused, stopped and
 *          works the tray open afterwards; how many tracks were played and how many calls
 *          were made on the disc player.
 * answer's numbers: the track afterwards, and the last track played. */
extern i16 disc_tracks;
extern i16 tracks_played;
extern i16 last_track_played;
extern i16 player_calls_made;
extern void CDControlWin_ButtonProc(int button);

static void draw_CDControlWin_ButtonProc(void)
{
    CDControlWin *window = (CDControlWin *)drawn_window;
    void *before = g_current_window;

    window->track = drawn.numbers[1];
    window->paused = (i16)(drawn.numbers[2] & 1);
    window->stopped = (i16)(drawn.numbers[2] >> 1 & 1);
    window->tray_open = (i16)(drawn.numbers[2] >> 2 & 1);
    g_current_window = drawn.numbers[5] ? drawn_window + PORT_DIALOG_BASE : 0;
    disc_tracks = drawn.more[0];
    tracks_played = 0;
    last_track_played = 0;
    player_calls_made = 0;
    CDControlWin_ButtonProc(drawn.numbers[0]);
    g_current_window = before;
    write_i16(window->paused);
    write_i16(window->stopped);
    write_i16(window->tray_open);
    write_i16(tracks_played);
    write_i16(player_calls_made);
    drawn_result = window->track;
    second_drawn_result = last_track_played;
}
static void run_CDControlWin_ButtonProc_cases(void) { run_drawn_cases(draw_CDControlWin_ButtonProc); }

/* numbers: the number of the text that is the title. */
static void draw_ReportWin_ColonyReportTop(void)
{
    g_misc_words[MISC_COLONY_ADVISOR_REPORT] = drawn.numbers[0];
    ReportWin_ColonyReportTop((ReportWin *)drawn_window);
}
static void run_ReportWin_ColonyReportTop_cases(void)
{
    run_drawn_cases(draw_ReportWin_ColonyReportTop);
}

/* numbers: the numbers of the texts that are the title and the four headings, then the
 * power the report is about. */
static void draw_ReportWin_ShipReportTop(void)
{
    g_misc_words[MISC_NAVAL_ADVISOR_REPORT] = drawn.numbers[0];
    g_misc_words[MISC_SHIP] = drawn.numbers[1];
    g_misc_words[MISC_CARGO] = drawn.numbers[2];
    g_misc_words[MISC_LOCATION] = drawn.numbers[3];
    g_misc_words[MISC_DESTINATION] = drawn.numbers[4];
    ReportWin_ShipReportTop((ReportWin *)drawn_window, drawn.numbers[5]);
}
static void run_ReportWin_ShipReportTop_cases(void) { run_drawn_cases(draw_ReportWin_ShipReportTop); }

/* numbers: the kind of entry the window lists. */
static void draw_PediaWin_DrawTitle(void)
{
    ((PediaWin *)drawn_window)->kind = drawn.numbers[0];
    PediaWin_DrawTitle((PediaWin *)drawn_window);
}
static void run_PediaWin_DrawTitle_cases(void) { run_drawn_cases(draw_PediaWin_DrawTitle); }

#define FOREST_FEATURE_WORD 0

extern void construct_index_list(VList *list) __asm__("_ZN5VListC1Ev");
extern void destroy_index_list(VList *list) __asm__("_ZN5VListD1Ev");
extern void PediaWin_FillListArea(PediaWin *w);

/* The place of the list's cursor among its items, or -1 where it is on none. */
static i16 index_cursor_place(const VList *list)
{
    long item = list->first;
    i16 place;

    for (place = 0; item != 0; place++) {
        if (item == list->cur)
            return place;
        item = (long)((void **)item)[1];
    }
    return -1;
}

/* Entry k is named by text (k * 7 + the first name) % 64, is in the group given and has
 * place k in it.
 * numbers: how many entries are listed, the page shown, the first name, the group, the
 *          word for a forest.
 * answer's numbers: where the list's cursor is left, and the length of the name kept. */
static void draw_PediaWin_FillListArea(void)
{
    PediaWin *window = (PediaWin *)drawn_window;
    VList *list = (VList *)window->list;
    int entry;

    construct_index_list(list);
    for (entry = 0; entry < drawn.numbers[0]; entry++)
        PediaWin_AddString(window, (entry * 7 + drawn.numbers[2]) % STORED_TEXTS,
                           drawn.numbers[3], entry);
    window->page = drawn.numbers[1];
    g_feature_words[FOREST_FEATURE_WORD] = drawn.numbers[4];
    g_display_name_buf[0] = 0;
    PediaWin_FillListArea(window);
    drawn_result = index_cursor_place(list);
    second_drawn_result = (i16)__builtin_strlen(g_display_name_buf);
    PediaWin_EmptyStringList(window);
    destroy_index_list(list);
}
static void run_PediaWin_FillListArea_cases(void) { run_drawn_cases(draw_PediaWin_FillListArea); }

/* PediaWin_DoFathersArticle
 * Entry k is father numbers[2] + k, of the fathers' group; father f is named by stored text
 * f % STORED_TEXTS. The encyclopedia's words and the fathers' articles of PEDIA_TEXTS are
 * served by name.
 * numbers: how many entries are listed, the place of the one chosen (-1 for none), the
 *          first entry's father. */
#define FATHERS_GROUP 5
#define FATHERS 25
#define PEDIA_TEXTS                                                                            \
    "PEDIA\0Cargo\nUnits\nTerrain\nJobs\nBuildings\nFounding Father\nConcepts\n\0"             \
    "FATHER0\0First words\0"                                                                   \
    "FATHER1\0{One} more\0"                                                                    \
    "FATHER2\0^Two\0"                                                                          \
    "FATHER7\0Seven and a half\0"                                                              \
    "FATHER8\0Eight\0"                                                                         \
    "FATHER9\0Nine^Lines\0"                                                                    \
    "FATHER22\0Twenty two\0"                                                                   \
    "FATHER23\0\0"                                                                             \
    "FATHER24\0Last of all\0"                                                                  \
    "\0"
extern void PediaWin_DoFathersArticle(PediaWin *o);
extern void serve_named_texts(const char *texts);

static void draw_PediaWin_DoFathersArticle(void)
{
    PediaWin *window = (PediaWin *)drawn_window;
    VList *list = (VList *)window->list;
    int entry;

    for (entry = 0; entry < FATHERS; entry++)
        g_fathers[entry].name = (i16)(entry % STORED_TEXTS);
    construct_index_list(list);
    for (entry = 0; entry < drawn.numbers[0]; entry++)
        PediaWin_AddString(window, 0, FATHERS_GROUP, drawn.numbers[2] + entry);
    window->sel = drawn.numbers[1];
    serve_named_texts(PEDIA_TEXTS);
    PediaWin_DoFathersArticle(window);
    serve_named_texts(0);
    g_wrap_font = 0;
    PediaWin_EmptyStringList(window);
    destroy_index_list(list);
}
static void run_PediaWin_DoFathersArticle_cases(void)
{
    run_drawn_cases(draw_PediaWin_DoFathersArticle);
}

#define MISC_WORDS 221

/* Misc word k names stored text k % STORED_TEXTS, so that each report's title differs. */
static void number_the_misc_words(void)
{
    int word;

    for (word = 0; word < MISC_WORDS; word++)
        g_misc_words[word] = word % STORED_TEXTS;
}

/* Misc words are numbered as number_the_misc_words does.
 * numbers: the power, the crosses it has and needs, the game's flags, whether counts are
 *          drawn over rows before.
 * answer's numbers: whether counts are drawn over rows afterwards. */
static void draw_ReportWin_ReportsReligious(void)
{
    Nation *nation = &g_nations[drawn.numbers[0]];

    nation->crosses = drawn.numbers[1];
    nation->need = drawn.numbers[2];
    g_game.game_flags = drawn.numbers[3];
    g_draw_labels = drawn.numbers[4];
    number_the_misc_words();
    ReportWin_ReportsReligious((ReportWin *)drawn_window, drawn.numbers[0]);
    drawn_result = g_draw_labels;
}
static void run_ReportWin_ReportsReligious_cases(void) { run_drawn_cases(draw_ReportWin_ReportsReligious); }

/* Misc words are numbered as number_the_misc_words does.
 * numbers: the power. */
static void draw_ReportWin_EconReport3(void)
{
    number_the_misc_words();
    ReportWin_EconReport3((ReportWin *)drawn_window, drawn.numbers[0]);
}
static void run_ReportWin_EconReport3_cases(void) { run_drawn_cases(draw_ReportWin_EconReport3); }

#define REPORT_TRIBES 8
#define REPORT_LEVELS 5
#define NATION_TREATIES 52
#define FIRST_TRIBE_NATION 4
#define TRIBE_DESTROYED 0x80
#define TREATY_MET 0x20
#define REPORT_MUSKETS 15

static const signed char report_muskets[] = { 0, 1, -3, 100, 127, -128 };
static const signed char report_horse_herds[] = { 0, 1, 2, -1, 99 };
static const i16 report_angers[] = { 0, 24, 25, 49, 50, 74, 75, 200, -5 };
static const signed char report_missions[] = { 0, 1, 2, 3, -1, 0x13 };
static const unsigned char report_unit_kinds[] = { 20, 22, 21, 0 };

/* With the seed s: tribe t is at level (t + s) % 5, with muskets, horse herds and anger
 * at the power from the tables above at (t + s) % 6, (3t + s) % 5 and (t + s) % 9; its
 * name is text (5t + 7) % STORED_TEXTS and its colour 0x40 + t. Settlement k belongs to
 * nation 4 + (5k + s) % 9 and holds mission (k + s) % 6 of the table above. Unit k
 * belongs to nation 4 + (3k + s) % 9, with the flag 0x10 for an odd k, and is of kind
 * (k + s) % 4 of the table above. Level l's words are texts 3l, 3l + 1 and 3l + 2,
 * the muskets' name text 33. Misc words are numbered as number_the_misc_words does. No
 * settlement is current before.
 * numbers: the power; the tribes it has met (low byte) and that are wiped out (high
 *          byte), tribe t at bit t; the seed; how many settlements and units there are;
 *          the treaty's other bits.
 * answer's numbers: the settlement and the tribe current afterwards. */
static void draw_ReportWin_ReportsIndian(void)
{
    int nation = drawn.numbers[0];
    int known = drawn.numbers[1];
    int seed = drawn.numbers[2];
    unsigned char *treaties = (unsigned char *)&g_nations[nation] + NATION_TREATIES;
    int item;

    for (item = 0; item < REPORT_TRIBES; item++) {
        Tribe *tribe = &g_tribes[item];

        tribe->level = (item + seed) % REPORT_LEVELS;
        tribe->flags = item | ((known >> (item + 8)) & 1 ? TRIBE_DESTROYED : 0);
        tribe->muskets = report_muskets[(item + seed) % 6];
        tribe->horse_herds = report_horse_herds[(item * 3 + seed) % 5];
        tribe->anger[nation] = report_angers[(item + seed) % 9];
        g_tribe[item].name = (item * 5 + 7) % STORED_TEXTS;
        g_tribe_colour[item] = 0x40 + item;
        treaties[FIRST_TRIBE_NATION + item] =
            ((known >> item) & 1 ? TREATY_MET : 0) | (drawn.numbers[5] & ~TREATY_MET);
    }
    for (item = 0; item < REPORT_LEVELS; item++) {
        g_level[item].name = item * 3;
        g_level[item].settlement = item * 3 + 1;
        g_level[item].settlements = item * 3 + 2;
    }
    g_goods_name_word[REPORT_MUSKETS] = 33;
    g_game.settlement_count = drawn.numbers[3];
    for (item = 0; item < drawn.numbers[3]; item++) {
        g_settlements[item].owner = FIRST_TRIBE_NATION + (item * 5 + seed) % 9;
        g_settlements[item].mission = report_missions[(item + seed) % 6];
    }
    g_game.unit_count = drawn.numbers[4];
    for (item = 0; item < drawn.numbers[4]; item++) {
        g_units[item].flags = (FIRST_TRIBE_NATION + (item * 3 + seed) % 9) | (item & 1) << 4;
        g_units[item].type = report_unit_kinds[(item + seed) % 4];
    }
    g_cur_settlement = 0;
    number_the_misc_words();
    ReportWin_ReportsIndian((ReportWin *)drawn_window, nation);
    drawn_result = g_cur_settlement;
    second_drawn_result = g_cur_tribe;
}
static void run_ReportWin_ReportsIndian_cases(void) { run_drawn_cases(draw_ReportWin_ReportsIndian); }

#define ECON_COLONIES 48
#define STOCKED_GOODS 16

/* Noted for the port's surface, with the area given. */
__attribute__((weak)) void GRPort_DrawRaisedRect(GRPort *port, RECT *area)
{
    note_area(note_call(DRAW_RAISED_RECT, port->win), area);
}

/* What the report window's two buttons are pressed through. */
static SButton econ_previous;
static SButton econ_next;

/* Colony k is named by the letters 'a' + k % 26 and 'A' + k / 26. Misc words are
 * numbered as number_the_misc_words does.
 * numbers: the power, the page shown, the colonies there are, the handles of the
 *          Previous and Next buttons' windows.
 * more: the first call noted (see note_call).
 * more after the case: for each of ECON_COLONIES colonies, its power (one byte) and its
 *          stock of each of STOCKED_GOODS kinds of goods.
 * answer's numbers: the page shown afterwards; whether the Previous and the Next button
 *          can be pressed afterwards, a byte each, Previous in the low one. */
static void draw_ReportWin_EconReport2(void)
{
    ReportWin *report = (ReportWin *)drawn_window;
    int colony;

    for (colony = 0; colony < ECON_COLONIES; colony++) {
        __builtin_memset(&g_colonies[colony], 0, sizeof g_colonies[colony]);
        g_colonies[colony].name[0] = 'a' + colony % 26;
        g_colonies[colony].name[1] = 'A' + colony / 26;
        read_exactly(&g_colonies[colony].nation, 1);
        read_exactly(g_colonies[colony].stock, sizeof g_colonies[colony].stock);
    }
    number_the_misc_words();
    g_game.colony_count = drawn.numbers[2];
    report->page = drawn.numbers[1];
    __builtin_memset(&econ_previous, 0, sizeof econ_previous);
    __builtin_memset(&econ_next, 0, sizeof econ_next);
    econ_previous.hwnd = drawn.numbers[3];
    econ_previous.enabled = UNTOUCHED_BYTE;
    econ_next.hwnd = drawn.numbers[4];
    econ_next.enabled = UNTOUCHED_BYTE;
    report->prev = &econ_previous;
    report->next = &econ_next;
    noting_a_stretch = 1;
    first_call_noted = drawn.more[0];
    calls_passed_over = 0;
    ReportWin_EconReport2(report, drawn.numbers[0]);
    noting_a_stretch = 0;
    drawn_result = report->page;
    second_drawn_result = (i16)((econ_previous.enabled & 0xff) | (econ_next.enabled & 0xff) << 8);
}
static void run_ReportWin_EconReport2_cases(void) { run_drawn_cases(draw_ReportWin_EconReport2); }

/* numbers: the popup's three colours, its text's, its other and its highlight; then the
 * two things asked for. */
static void draw_Popup_do_colors(void)
{
    __builtin_memset(&popup, 0, sizeof popup);
    popup.text_color = drawn.numbers[0];
    popup.f94 = drawn.numbers[1];
    popup.hilite_color = drawn.numbers[2];
    Popup_do_colors(&popup, drawn.numbers[3], drawn.numbers[4]);
}
static void run_Popup_do_colors_cases(void) { run_drawn_cases(draw_Popup_do_colors); }

#define TERRAIN_KINDS 29

/* A desktop as wide as a case says, for the routines that ask how wide it is. */
static void give_desktop_of_width(int width)
{
    given.desktop[0] = 0;
    given.desktop[1] = 0;
    given.desktop[2] = width;
    given.desktop[3] = 100;
}

/* Terrain kind k has text k for its name.
 * numbers: the kind of terrain; where the line is written, across and down; the words for
 *          a lake and for a forest; the desktop's width.
 * answer's number: where the next line goes, down. */
static void draw_InfoTerrain(void)
{
    int x = drawn.numbers[1];
    int y = drawn.numbers[2];
    int kind;

    for (kind = 0; kind < TERRAIN_KINDS; kind++)
        g_terrain_rows[kind].name = (unsigned short)kind;
    g_misc_words[MISC_LAKE] = drawn.numbers[3];
    g_feature_words[0] = drawn.numbers[4];
    give_desktop_of_width(drawn.numbers[5]);
    InfoTerrain((GRPort *)drawn_window, drawn.numbers[0], &x, &y);
    drawn_result = (i16)y;
}
static void run_InfoTerrain_cases(void) { run_drawn_cases(draw_InfoTerrain); }

/* numbers: the feature; where the line is written, across and down; the text that is the
 *          feature's name; a number left unread; the desktop's width.
 * answer's number: where the next line goes, down. */
static void draw_InfoTerrain2(void)
{
    int x = drawn.numbers[1];
    int y = drawn.numbers[2];

    g_feature_words[drawn.numbers[0]] = drawn.numbers[3];
    give_desktop_of_width(drawn.numbers[5]);
    InfoTerrain2((GRPort *)drawn_window, drawn.numbers[0], &x, &y);
    drawn_result = (i16)y;
}
static void run_InfoTerrain2_cases(void) { run_drawn_cases(draw_InfoTerrain2); }

#define CUSTOMIZE_BOXES 12

/* The dialog's boxes follow the part of it every game window has. The box asked for is
 * the case's inside; the others are left untouched, as is all else but what says which
 * family the mouse is choosing in, which follows the boxes, eight numbers, the two
 * buttons, a drawing port and two more numbers.
 * numbers: the box, and the family the mouse is choosing in. */
static void draw_Customize_DrawBoxText(void)
{
    RECT *boxes = (RECT *)(drawn_window + PORT_SIZEOF_GAMEWIN);
    i16 *family = (i16 *)((char *)(boxes + CUSTOMIZE_BOXES) + 8 * sizeof(i16)
                          + 2 * PORT_SIZEOF_SBUTTON + PORT_SIZEOF_GRPORT + 2 * sizeof(i16));
    RECT *asked = &boxes[drawn.numbers[0]];

    asked->left = drawn.inside[0];
    asked->top = drawn.inside[1];
    asked->right = drawn.inside[2];
    asked->bottom = drawn.inside[3];
    *family = drawn.numbers[1];
    Customize_DrawBoxText((void *)drawn_window, drawn.numbers[0]);
}
static void run_Customize_DrawBoxText_cases(void) { run_drawn_cases(draw_Customize_DrawBoxText); }

/* The case's window is the main window's.
 * numbers: the game's flags; the handle of the menus; whether the main window has a menu.
 * answer's number: the game's flags afterwards. */
static void draw_StartCheat(void)
{
    EventWin *main_window = (EventWin *)&g_main_win;

    g_game.game_flags = drawn.numbers[0];
    g_menu_owner.hmenu = drawn.numbers[1];
    main_window->win = (void *)drawn.window;
    main_window->menu = drawn.numbers[2] ? (void *)&g_menu_owner : 0;
    StartCheat();
    drawn_result = (i16)g_game.game_flags;
}
static void run_StartCheat_cases(void) { run_drawn_cases(draw_StartCheat); }

/* A picture drawn is noted for the port's surface: where, and which picture, by the left
 * edge of its bounds. Its shape drawn is noted the same way, with the mode. */
static RECT *note_picture(int call, RECT *drawn_on, Sprite *picture, GRPort *port, int x, int y,
                          int mode)
{
    struct noted_call *note = note_call(call, port->win);

    note->numbers[0] = x;
    note->numbers[1] = y;
    note->numbers[2] = mode;
    note->long_number = (far_ref)picture->bounds.left;
    __builtin_memset(drawn_on, 0, sizeof *drawn_on);
    return drawn_on;
}

__attribute__((weak)) RECT *Sprite_Draw(RECT *out, Sprite *s, GRPort *port, int px, int py)
{
    return note_picture(DRAW_SPRITE, out, s, port, px, py, 0);
}

__attribute__((weak)) RECT *Sprite_DrawMono(RECT *out, Sprite *sprite, GRPort *port, int px,
                                            int py, unsigned char mode)
{
    return note_picture(DRAW_SPRITE_SHAPE, out, sprite, port, px, py, mode);
}

/* Whether rows of icons are drawn with their counts. */
__attribute__((weak)) int g_draw_labels;

/* numbers: the picture; where it is drawn, across and down; the parts to draw. */
static void draw_draw_sprite_with_shadow(void)
{
    draw_sprite_with_shadow(drawn_window, &g_icon_sprites[drawn.numbers[0]], drawn.numbers[1],
                            drawn.numbers[2], drawn.numbers[3]);
}
static void run_draw_sprite_with_shadow_cases(void)
{
    run_drawn_cases(draw_draw_sprite_with_shadow);
}

static void draw_PieceIconDraw(void)
{
    PieceIconDraw((GRPort *)drawn_window, drawn.numbers[0], drawn.numbers[1], drawn.numbers[2],
                  drawn.numbers[3]);
}
static void run_PieceIconDraw_cases(void) { run_drawn_cases(draw_PieceIconDraw); }

/* The game keeps its pictures in one table: the grounds, the terrain pictures, the
 * overlays, the icons, the flags' pictures, the background tile and the route panel. A
 * routine that counts past the grounds reaches the terrain pictures, and init_sprites
 * numbers them all from the grounds on. The oracle holds them the same way. */
#define LABEL_STRING(name) #name
#define LABEL_OF(prefix, name) LABEL_STRING(prefix) name
#define LABEL(name) LABEL_OF(__USER_LABEL_PREFIX__, name)
#define PICTURE_BYTES 0x20
_Static_assert(sizeof(Sprite) == PICTURE_BYTES, "a picture is the game's size");
#define ICON_PICTURES 0x84
#define FLAG_PICTURES 0x12
__attribute__((weak)) struct {
    Sprite grounds[GROUND_PICTURES];
    Sprite terrain[TERRAIN_PICTURES];
    Sprite overlays[OVERLAY_PICTURES];
    Sprite icons[ICON_PICTURES];
    Sprite flags[FLAG_PICTURES];
    Sprite background_tile;
    Sprite route_panel;
} grounds_then_terrain_pictures __asm__(LABEL("g_art_base"));
#define ALL_PICTURES (sizeof grounds_then_terrain_pictures / PICTURE_BYTES)
__asm__(".weak " LABEL("g_terrain_sprites") "\n"
        ".set " LABEL("g_terrain_sprites") ", " LABEL("g_art_base") " + 0x360\n");
_Static_assert(GROUND_PICTURES * PICTURE_BYTES == 0x360, "the terrain pictures follow the grounds");

/* The map's pictures and where the square being drawn goes, which the oracle's globals
 * lack, and the plane of sites and the seam block the square's edges and overlays are read
 * from. */
__attribute__((weak)) Sprite g_edge_sprites[EDGE_PICTURES];
__attribute__((weak)) Sprite g_overlay_sprites[OVERLAY_PICTURES];
__attribute__((weak)) GRPort g_map_port;
__attribute__((weak)) unsigned char g_icon_dx;
__attribute__((weak)) unsigned char g_icon_dy;
__attribute__((weak)) int g_draw_px;
__attribute__((weak)) int g_draw_py;
__attribute__((weak)) unsigned char *g_draw_pix;

extern void GenerateTerrainSprite(GRPort *dst, unsigned char kind, int x, int y);
extern void draw_terrain_sprite(unsigned char kind);
extern void draw_neighbor_sprite(void);
extern void draw_tile_with_overlays(unsigned char kind);

static unsigned char sites_around_the_square[SITE_PLANE_BYTES];
static unsigned char seams_of_the_square[SEAM_BYTES];

/* Each picture of the map is numbered by the left edge of its bounds: the first of each
 * table at its own base. */
static void number_pictures(Sprite *pictures, int count, int first_number)
{
    int picture;

    for (picture = 0; picture < count; picture++) {
        __builtin_memset(&pictures[picture], 0, sizeof pictures[picture]);
        pictures[picture].bounds.left = first_number + picture;
    }
}

/* init_water_sprites
 * case:   the sprite sheet's surface before (32-bit); the width and the height of the
 *         sheet's picture (16-bit each)
 * answer: the bounds of every ground and terrain picture, each first numbered by its
 *         place in the table and marked by which cut it holds if it holds one; the sheet's
 *         bytes after its class pointer; how many calls were made on the system (one byte)
 *         and the calls */
extern void init_water_sprites(void);

static void run_init_water_sprites_cases(void)
{
    struct {
        far_ref surface;
        i16 size[2];
    } __attribute__((packed)) sheet_given;
    int picture;

    extracts_mark_pictures = 1;
    while (read_exactly(&sheet_given, sizeof sheet_given)) {
        number_pictures(g_art_base, GROUND_PICTURES + TERRAIN_PICTURES, 0);
        __builtin_memset(&g_sprite_sheet, 0, sizeof g_sprite_sheet);
        g_sprite_sheet.win = (void *)sheet_given.surface;
        picture_given.width = sheet_given.size[0];
        picture_given.height = sheet_given.size[1];
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        pictures_cut = 0;
        init_water_sprites();
        for (picture = 0; picture < GROUND_PICTURES + TERRAIN_PICTURES; picture++)
            write_exactly(&g_art_base[picture].bounds, sizeof g_art_base[picture].bounds);
        write_exactly((char *)&g_sprite_sheet + sizeof g_sprite_sheet.vptr,
                      sizeof g_sprite_sheet - sizeof g_sprite_sheet.vptr);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    extracts_mark_pictures = 0;
}

/* init_cloak_sprites
 * case:   none but its count: one byte that says nothing
 * answer: the bounds of every edge picture, each first numbered from FIRST_EDGE_PICTURE and
 *         marked by which cut it holds; how many calls were made on the system (one byte)
 *         and the calls. The ground and terrain pictures are numbered by their place in
 *         their one table. */
extern void init_cloak_sprites(void);

static void run_init_cloak_sprites_cases(void)
{
    unsigned char unused;
    int picture;

    extracts_mark_pictures = 1;
    while (read_exactly(&unused, 1)) {
        number_pictures(g_art_base, GROUND_PICTURES + TERRAIN_PICTURES, 0);
        number_pictures(g_edge_sprites, EDGE_PICTURES, FIRST_EDGE_PICTURE);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        pictures_cut = 0;
        init_cloak_sprites();
        for (picture = 0; picture < EDGE_PICTURES; picture++)
            write_exactly(&g_edge_sprites[picture].bounds, sizeof g_edge_sprites[picture].bounds);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    extracts_mark_pictures = 0;
}

/* The colours read off the sheet of pictures, as many bytes as the game keeps for them. */
#define TERRAIN_COLOURS 0x1e
__attribute__((weak)) unsigned char g_terrain_colour[TERRAIN_COLOURS];

/* The system answers where a dot of a held surface is with the place of one byte, which
 * holds a colour made from the port's surface and the dot's place, so that a dot read
 * from the wrong port or the wrong place reads a colour of its own. */
__attribute__((weak)) char *GRPort_PixelMap(GRPort *port, int x, int y)
{
    static char dot;

    dot = (char)(unsigned char)((u32)(far_ref)port->win + (u32)(u16)x * 251 + (u32)(u16)y * 241);
    return &dot;
}

/* init_sprites
 * case:   the sprite sheet's surface before (32-bit); the width and the height of every
 *         sheet's picture (16-bit each); the first call noted (16-bit)
 * answer: the bounds of every picture of the game's table and of every edge picture, each
 *         first numbered by its place in its table and marked by which cut it holds if it
 *         holds one; the terrain colours; the sheet's bytes after its class pointer; how
 *         many of the calls from the first noted on were noted (one byte) and those calls */
extern void init_sprites(void);

static void run_init_sprites_cases(void)
{
    struct {
        far_ref surface;
        i16 size[2];
        i16 first_call;
    } __attribute__((packed)) sheets_given;
    unsigned picture;

    extracts_mark_pictures = 1;
    noting_a_stretch = 1;
    while (read_exactly(&sheets_given, sizeof sheets_given)) {
        number_pictures((Sprite *)&grounds_then_terrain_pictures, ALL_PICTURES, 0);
        number_pictures(g_edge_sprites, EDGE_PICTURES, FIRST_EDGE_PICTURE);
        __builtin_memset(g_terrain_colour, 0, sizeof g_terrain_colour);
        __builtin_memset(&g_sprite_sheet, 0, sizeof g_sprite_sheet);
        g_sprite_sheet.win = (void *)sheets_given.surface;
        picture_given.width = sheets_given.size[0];
        picture_given.height = sheets_given.size[1];
        first_call_noted = sheets_given.first_call;
        calls_passed_over = 0;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        pictures_cut = 0;
        init_sprites();
        for (picture = 0; picture < ALL_PICTURES; picture++)
            write_exactly(&((Sprite *)&grounds_then_terrain_pictures)[picture].bounds, sizeof(RECT));
        for (picture = 0; picture < EDGE_PICTURES; picture++)
            write_exactly(&g_edge_sprites[picture].bounds, sizeof g_edge_sprites[picture].bounds);
        write_exactly(g_terrain_colour, sizeof g_terrain_colour);
        write_exactly((char *)&g_sprite_sheet + sizeof g_sprite_sheet.vptr,
                      sizeof g_sprite_sheet - sizeof g_sprite_sheet.vptr);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    noting_a_stretch = 0;
    extracts_mark_pictures = 0;
}

/* numbers: the picture; how far the square's pictures are moved across and down within it;
 * where the square is, across and down. The map's port is the case's surface. */
static void set_up_drawn_map_square(void)
{
    number_pictures(g_terrain_sprites, TERRAIN_PICTURES, FIRST_TERRAIN_PICTURE);
    number_pictures(g_edge_sprites, EDGE_PICTURES, FIRST_EDGE_PICTURE);
    number_pictures(g_art_base, GROUND_PICTURES, FIRST_GROUND_PICTURE);
    number_pictures(g_overlay_sprites, OVERLAY_PICTURES, FIRST_OVERLAY_PICTURE);
    __builtin_memset(&g_map_port, 0, sizeof g_map_port);
    g_map_port.win = (void *)drawn.surface;
    g_icon_dx = (unsigned char)drawn.numbers[1];
    g_icon_dy = (unsigned char)drawn.numbers[2];
    g_draw_px = drawn.numbers[3];
    g_draw_py = drawn.numbers[4];
}

/* numbers: the picture; where it is drawn, across and down. */
static void draw_GenerateTerrainSprite(void)
{
    set_up_drawn_map_square();
    GenerateTerrainSprite((GRPort *)drawn_window, (unsigned char)drawn.numbers[0],
                          drawn.numbers[1], drawn.numbers[2]);
}
static void run_GenerateTerrainSprite_cases(void) { run_drawn_cases(draw_GenerateTerrainSprite); }

static void draw_draw_terrain_sprite(void)
{
    set_up_drawn_map_square();
    draw_terrain_sprite((unsigned char)drawn.numbers[0]);
}
static void run_draw_terrain_sprite_cases(void) { run_drawn_cases(draw_draw_terrain_sprite); }

/* The square is in the middle of a map SITE_PLANE_COLUMNS wide.
 * numbers: the seen bit; then as for the other squares drawn.
 * more: the sites above, below, left and right of the square. */
static void draw_draw_neighbor_sprite(void)
{
    unsigned char *square = &sites_around_the_square[SITE_PLANE_BYTES / 2];

    set_up_drawn_map_square();
    __builtin_memset(sites_around_the_square, 0, sizeof sites_around_the_square);
    g_map_size.w = SITE_PLANE_COLUMNS;
    square[-SITE_PLANE_COLUMNS] = (unsigned char)drawn.more[0];
    square[SITE_PLANE_COLUMNS] = (unsigned char)drawn.more[1];
    square[-1] = (unsigned char)drawn.more[2];
    square[1] = (unsigned char)drawn.more[3];
    g_draw_site_loc = square;
    g_draw_mask = (unsigned char)drawn.numbers[0];
    draw_neighbor_sprite();
}
static void run_draw_neighbor_sprite_cases(void) { run_drawn_cases(draw_draw_neighbor_sprite); }

/* The square's overlays start SQUARE_SEAMS_START bytes into the seam block.
 * numbers: as for the other squares drawn. more: the square's four overlays. */
static void draw_draw_tile_with_overlays(void)
{
    int overlay;

    set_up_drawn_map_square();
    __builtin_memset(seams_of_the_square, 0, sizeof seams_of_the_square);
    for (overlay = 0; overlay < SQUARE_OVERLAYS; overlay++)
        seams_of_the_square[SQUARE_SEAMS_START + overlay] = (unsigned char)drawn.more[overlay];
    g_draw_pix = seams_of_the_square + SQUARE_SEAMS_START;
    draw_tile_with_overlays((unsigned char)drawn.numbers[0]);
}
static void run_draw_tile_with_overlays_cases(void)
{
    run_drawn_cases(draw_draw_tile_with_overlays);
}

/* GenerateTerrainTile
 * The seam block has the handle TILE_SEAM_HANDLE and holds TILE_SEAM_BYTES bytes, the one at
 * each place being tile_seams at that place modulo their count.
 * numbers: the ground; where it is drawn, across and down; the square's column and row;
 *          how many columns the map has */
#define TILE_SEAM_HANDLE 9
#define TILE_SEAM_BYTES 64
#define TILE_SEAM_KINDS 8

extern void GenerateTerrainTile(GRPort *dst, unsigned char kind, int x, int y, int col,
                                int row);

static const signed char tile_seams[TILE_SEAM_KINDS] = { -1, 0, 0x2b, 5, -128, 17, -2, 30 };
static unsigned char seam_block_of_tiles[TILE_SEAM_BYTES];

static void draw_GenerateTerrainTile(void)
{
    int place;

    set_up_drawn_map_square();
    for (place = 0; place < TILE_SEAM_BYTES; place++)
        seam_block_of_tiles[place] = (unsigned char)tile_seams[place % TILE_SEAM_KINDS];
    memory_by_handle[TILE_SEAM_HANDLE] = seam_block_of_tiles;
    g_seam_handle = TILE_SEAM_HANDLE;
    g_map_size.w = drawn.numbers[5];
    GenerateTerrainTile((GRPort *)drawn_window, (unsigned char)drawn.numbers[0],
                        drawn.numbers[1], drawn.numbers[2], drawn.numbers[3],
                        drawn.numbers[4]);
}
static void run_GenerateTerrainTile_cases(void) { run_drawn_cases(draw_GenerateTerrainTile); }

/* map_draw_square
 * Each case is followed by a map DRAWN_MAP_COLUMNS squares wide and DRAWN_MAP_ROWS high: its
 * planes of terrain, features, continents and sites, a byte for each square. Every kind of
 * terrain has the bonus resource of its number modulo RESOURCE_KINDS. The eight directions go
 * round from north, and the four sides are north, south, west and east.
 * numbers: whether the square is on the map's border; then as for the other squares drawn;
 *          the map mode.
 * more: the seen bit; the scenery seed; the square's column and row; its four overlays; the
 *       width and height of a square on the map.
 * Written before what is drawn: the square's feature, site, terrain and class bytes, the land
 * around it as the scan of its coast leaves it, and how far pictures are moved across and
 * down. */
#define DRAWN_MAP_COLUMNS 6
#define DRAWN_MAP_ROWS 6
#define DRAWN_MAP_SQUARES (DRAWN_MAP_COLUMNS * DRAWN_MAP_ROWS)
#define DRAWN_MAP_PLANES 4
#define TERRAIN_KINDS 32
#define RESOURCE_KINDS 14
#define COMPASS_STEPS 9
#define SIDE_STEPS 5

static unsigned char drawn_map[DRAWN_MAP_PLANES][DRAWN_MAP_SQUARES];
static const signed char compass_columns[COMPASS_STEPS] = {0, 1, 1, 1, 0, -1, -1, -1, 0};
static const signed char compass_rows[COMPASS_STEPS] = {-1, -1, 0, 1, 1, 1, 0, -1, 0};
static const signed char side_columns[SIDE_STEPS] = {0, 0, -1, 1, 0};
static const signed char side_rows[SIDE_STEPS] = {-1, 1, 0, 0, 0};

static void set_up_drawn_map(void)
{
    int terrain;
    int position;

    read_exactly(drawn_map, sizeof drawn_map);
    g_map_size.w = DRAWN_MAP_COLUMNS;
    g_map_size.h = DRAWN_MAP_ROWS;
    g_plane0 = drawn_map[0];
    g_plane1 = drawn_map[1];
    g_plane2 = drawn_map[2];
    g_plane3 = drawn_map[3];
    for (terrain = 0; terrain < TERRAIN_KINDS; terrain++)
        g_terrain_bonus[terrain] = terrain % RESOURCE_KINDS;
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    __builtin_memcpy(g_ortho_dx, side_columns, SIDE_STEPS);
    __builtin_memcpy(g_ortho_dy, side_rows, SIDE_STEPS);
    g_map_mode = drawn.numbers[5];
    g_draw_mask = (unsigned char)drawn.more[0];
    g_scenery_seed = drawn.more[1];
    g_draw_x = drawn.more[2];
    g_draw_y = drawn.more[3];
    position = g_draw_y * DRAWN_MAP_COLUMNS + g_draw_x;
    g_draw_map_loc = drawn_map[0] + position;
    g_draw_feature_loc = drawn_map[1] + position;
    g_draw_site_loc = drawn_map[3] + position;
    g_tile_w = drawn.more[8];
    g_tile_h = drawn.more[9];
    g_sq_feature = g_sq_site = g_sq_terrain = g_sq_class = 0;
    g_sq_land_neighbours = g_sq_land_mask = 0;
    __builtin_memset(g_sq_corner_bits, 0, 4);
}

static void draw_map_draw_square(void)
{
    int overlay;

    set_up_drawn_map_square();
    set_up_drawn_map();
    __builtin_memset(seams_of_the_square, 0, sizeof seams_of_the_square);
    for (overlay = 0; overlay < SQUARE_OVERLAYS; overlay++)
        seams_of_the_square[SQUARE_SEAMS_START + overlay] = (unsigned char)drawn.more[4 + overlay];
    g_draw_pix = seams_of_the_square + SQUARE_SEAMS_START;
    map_draw_square(drawn.numbers[0]);
    write_exactly(&g_sq_feature, 1);
    write_exactly(&g_sq_site, 1);
    write_exactly(&g_sq_terrain, 1);
    write_exactly(&g_sq_class, 1);
    write_exactly(&g_sq_land_neighbours, 1);
    write_exactly(&g_sq_land_mask, 1);
    write_exactly(g_sq_corner_bits, 4);
    write_exactly(&g_icon_dx, 1);
    write_exactly(&g_icon_dy, 1);
}
static void run_map_draw_square_cases(void) { run_drawn_cases(draw_map_draw_square); }

/* GenerateTerrain
 * Each case is followed by a map as for map_draw_square, drawn on the case's window. The
 * seam block is the region's, as for GenerateTerrainMapRegion.
 * numbers: as for map_draw_square, where the square is drawn being where the picture goes.
 * more: as for map_draw_square, the width of a square being the size of the square drawn;
 *       the overlays are unused.
 * Written before what is drawn: the square's terrain and class bytes, the land around it
 * as the scan of its coast leaves it, and where in the terrain and feature planes the
 * square is. */
extern unsigned char g_tile_terrain;
extern unsigned char g_tile_terrain_class;
extern unsigned char g_tile_land_neighbours;
extern unsigned char g_tile_land_mask;
extern unsigned char g_tile_corner_bits[];
extern unsigned char *g_tile_map_loc;
extern unsigned char *g_tile_feature_loc;

static void set_up_seam_block_of_the_region(void);

static void draw_GenerateTerrain(void)
{
    set_up_drawn_map_square();
    set_up_drawn_map();
    set_up_seam_block_of_the_region();
    g_tile_terrain = g_tile_terrain_class = 0;
    g_tile_land_neighbours = g_tile_land_mask = 0;
    __builtin_memset(g_tile_corner_bits, 0, 4);
    g_tile_map_loc = g_tile_feature_loc = 0;
    GenerateTerrain((GRPort *)drawn_window, g_draw_x, g_draw_y, g_draw_px, g_draw_py, g_tile_w);
    write_exactly(&g_tile_terrain, 1);
    write_exactly(&g_tile_terrain_class, 1);
    write_exactly(&g_tile_land_neighbours, 1);
    write_exactly(&g_tile_land_mask, 1);
    write_exactly(g_tile_corner_bits, 4);
    write_i16((i16)(g_tile_map_loc - drawn_map[0]));
    write_i16((i16)(g_tile_feature_loc - drawn_map[1]));
}
static void run_GenerateTerrain_cases(void) { run_drawn_cases(draw_GenerateTerrain); }

/* The surface of a picture a window is drawn from, told from the window's own. */
#define PICTURE_SURFACE_MARK 0x11110000u

/* GenerateTerrainMapRegion
 * Each case is followed by a map as for map_draw_square. The seam block has the handle
 * REGION_SEAM_HANDLE and holds REGION_SEAM_BYTES bytes, the one at each place being the
 * place's own number modulo REGION_OVERLAY_KINDS, or none where that is past the overlays.
 * numbers: the region's first column and row, its width and height, the nation it is drawn
 *          for; the map mode.
 * more: unused; the scenery seed; the column and row the map is centred on; the width and
 *       height of the map window's frame; the map window's zoom; the frame's left and top.
 * Written before what is drawn: the view, where the last square drawn was and how far
 * across and down, the seen mask, where the plane bytes were read last, and the square's
 * state as for map_draw_square. */
#define REGION_SEAM_HANDLE 10
#define REGION_SEAM_BYTES (DRAWN_MAP_SQUARES * 4)
#define REGION_OVERLAY_KINDS 0x31
#define NO_OVERLAY 0xff

extern void GenerateTerrainMapRegion(int x, int y, int w, int h, int nation);

static unsigned char seam_block_of_the_region[REGION_SEAM_BYTES];

static void set_up_map_window_of_the_region(void)
{
    ColChild *child = (ColChild *)&g_map_window;

    __builtin_memset(&g_map_window, 0, sizeof g_map_window);
    g_map_center_x = drawn.more[2];
    g_map_center_y = drawn.more[3];
    child->rect.left = drawn.more[7];
    child->rect.top = drawn.more[8];
    child->rect.right = drawn.more[7] + drawn.more[4];
    child->rect.bottom = drawn.more[8] + drawn.more[5];
    g_map_window.zoom = drawn.more[6];
}

static void set_up_seam_block_of_the_region(void)
{
    int place;

    for (place = 0; place < REGION_SEAM_BYTES; place++) {
        int overlay = place % REGION_OVERLAY_KINDS;
        seam_block_of_the_region[place] = overlay < OVERLAY_PICTURES ? overlay : NO_OVERLAY;
    }
    memory_by_handle[REGION_SEAM_HANDLE] = seam_block_of_the_region;
    g_seam_handle = REGION_SEAM_HANDLE;
}

static void set_up_drawn_region(void)
{
    set_up_drawn_map_square();
    set_up_drawn_map();
    set_up_map_window_of_the_region();
    set_up_seam_block_of_the_region();
}

static void write_drawn_region(void)
{
    write_i16(g_view_w);
    write_i16(g_view_h);
    write_i16(g_view_x0);
    write_i16(g_view_y0);
    write_i16(g_view_x1);
    write_i16(g_view_y1);
    write_i16(g_tile_w);
    write_i16(g_tile_h);
    write_i16(g_draw_x);
    write_i16(g_draw_y);
    write_i16(g_draw_px);
    write_i16(g_draw_py);
    write_exactly(&g_draw_mask, 1);
    write_i16((i16)(g_draw_map_loc - drawn_map[0]));
    write_i16((i16)(g_draw_feature_loc - drawn_map[1]));
    write_i16((i16)(g_draw_site_loc - drawn_map[3]));
    write_exactly(&g_sq_feature, 1);
    write_exactly(&g_sq_site, 1);
    write_exactly(&g_sq_terrain, 1);
    write_exactly(&g_sq_class, 1);
    write_exactly(&g_sq_land_neighbours, 1);
    write_exactly(&g_sq_land_mask, 1);
    write_exactly(g_sq_corner_bits, 4);
    write_exactly(&g_icon_dx, 1);
    write_exactly(&g_icon_dy, 1);
}

static void draw_GenerateTerrainMapRegion(void)
{
    set_up_drawn_region();
    GenerateTerrainMapRegion(drawn.numbers[0], drawn.numbers[1], drawn.numbers[2],
                             drawn.numbers[3], drawn.numbers[4]);
    write_drawn_region();
}
static void run_GenerateTerrainMapRegion_cases(void)
{
    run_drawn_cases(draw_GenerateTerrainMapRegion);
}

/* GenerateTerrainMap
 * As for GenerateTerrainMapRegion, of which only the nation is used. */
extern void GenerateTerrainMap(int nation);

static void draw_GenerateTerrainMap(void)
{
    set_up_drawn_region();
    GenerateTerrainMap(drawn.numbers[4]);
    write_drawn_region();
}
static void run_GenerateTerrainMap_cases(void) { run_drawn_cases(draw_GenerateTerrainMap); }

/* PieceInit: as a system case, the flag's picture marked with the first number and the
 * port a unit's picture is put together in drawing on the window object's window. */
extern void PieceInit(void);

static void piece_init_over_the_case(void)
{
    g_flag_sprite.bounds.left = given.numbers[0];
    g_icon_port.win = (void *)given.window;
    PieceInit();
}
GIVING_NOTHING_RUNNER(piece_init_over_the_case)

/* preload_pictures
 * The game's random numbers start from the system's answer; the answer is where they stand
 * after. */
extern void preload_pictures(void);

static long preload_pictures_over_the_case(void)
{
    generator_state = (u32)given.system_answer;
    preload_pictures();
    return (long)(u32)generator_state;
}
GIVING_NUMBER_RUNNER(preload_pictures_over_the_case)

/* redraw_map_in_mode
 * As for GenerateTerrainMap, the mode being the first number and the mode before the
 * second. Written before what is drawn: as for GenerateTerrainMap, then the mode after. */
extern void redraw_map_in_mode(int nation, int mode);

static void draw_redraw_map_in_mode(void)
{
    set_up_drawn_region();
    g_redraw_mode = drawn.numbers[1];
    redraw_map_in_mode(drawn.numbers[4], drawn.numbers[0]);
    write_drawn_region();
    write_i16(g_redraw_mode);
}
static void run_redraw_map_in_mode_cases(void) { run_drawn_cases(draw_redraw_map_in_mode); }

/* MapWin_RevealHiddenTerrain
 * As for GenerateTerrainMapRegion, of which only the nation and the map mode are used, and
 * the game's map window is the case's window with the frame and zoom given. The map's
 * picture is a surface of its own.
 * numbers: whether the whole map is shown, then as for GenerateTerrainMapRegion.
 * Written before what is drawn: as for GenerateTerrainMapRegion, then the map mode. */
extern void MapWin_RevealHiddenTerrain(void *w);

static void draw_MapWin_RevealHiddenTerrain(void)
{
    ColChild *child = (ColChild *)&g_map_window;
    RECT frame;
    int zoom;

    set_up_drawn_region();
    frame = child->rect;
    zoom = g_map_window.zoom;
    __builtin_memcpy(&g_map_window, drawn_window, sizeof g_map_window);
    child->rect = frame;
    g_map_window.zoom = zoom;
    g_map_port.win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    g_game.reveal_all = drawn.numbers[0];
    g_game.view_nation = drawn.numbers[4];
    MapWin_RevealHiddenTerrain(&g_map_window);
    write_drawn_region();
    write_i16(g_map_mode);
}
static void run_MapWin_RevealHiddenTerrain_cases(void)
{
    run_drawn_cases(draw_MapWin_RevealHiddenTerrain);
}

/* Opening_DoMonsters, Opening_UnDoMonsters
 * Each case is followed by MONSTER_EVENTS events of the opening's creatures (time, count and
 * kind, 16-bit each) and its MONSTER_SLOTS slots (shown, a byte left as given, frame and
 * count). The opening's port is the case's surface, and each table of its creatures'
 * pictures is numbered from its own base.
 * numbers: the step of the scroll.
 * Written before what is drawn: the slots. */
#define MONSTER_EVENTS 8
#define MONSTER_SLOTS 7

/* The opening screen's object as the game lays it out, with only the fields the two
 * routines use named. Opening is a C++ class, so the C runner cannot name it. */
#define OPENING_BYTES 0x1e88
#define CREDIT_BANNERS 0x15

static struct {
    char before_port1[0xc4];
    GRPort port1;
    GRPort port2;
    char before_ship_path[0x53e - 0x110];
    Point *ship_path;
    CreditCue *credit_times;
    char before_monster_events[0x54a - 0x546];
    AnimEvent *monster_events;
    i16 frame;
    i16 state;
    RECT source_rect;
    RECT dest_rect;
    i16 sprite_x;
    i16 sprite_y;
    i32 deadline;
    char skip;
    char before_logo;
    Sprite logo;
    Sprite ship_state1[0x12];
    Sprite monster1[0xd];
    Sprite ship_state2[0x36];
    Sprite monster2[0x10];
    Sprite monster3[0xe];
    Sprite monster4[0x16];
    Sprite ship_state0[8];
    Sprite timed_monster[8];
    Sprite monster5[0xb];
    Sprite monster6[0xd];
    Sprite credit_banners[CREDIT_BANNERS];
    MonsterSlot monster_slots[MONSTER_SLOTS];
    char sequence_done;
    char before_scroll;
    i16 scroll;
    i16 credit_index;
    char credit_shown;
    char before_ship_sprite;
    Sprite *ship_sprite;
    i16 ship_x;
    i16 ship_y;
    char sound_played;
    char after_sound_played[OPENING_BYTES - 0x1e87];
} __attribute__((packed)) opening;

_Static_assert(sizeof opening == OPENING_BYTES, "the opening is not the game's size");
_Static_assert(__builtin_offsetof(__typeof__(opening), monster_slots) == 0x1e4c,
               "the opening's monster slots are not where the game has them");
_Static_assert(__builtin_offsetof(__typeof__(opening), sound_played) == 0x1e86,
               "the opening's note of its tune is not where the game has it");
_Static_assert(__builtin_offsetof(__typeof__(opening), port2) == 0xea,
               "the opening's port of what is behind the ship is not where the game has it");
_Static_assert(__builtin_offsetof(__typeof__(opening), ship_path) == 0x53e,
               "the opening's ship's path is not where the game has it");
_Static_assert(__builtin_offsetof(__typeof__(opening), logo) == 0x56c,
               "the opening's logo is not where the game has it");
_Static_assert(__builtin_offsetof(__typeof__(opening), ship_state0) == 0x16ac,
               "the opening's ship's frames are not where the game has them");
_Static_assert(__builtin_offsetof(__typeof__(opening), credit_times) == 0x542,
               "the opening's credits are not where the game has them");
_Static_assert(__builtin_offsetof(__typeof__(opening), credit_banners) == 0x1bac,
               "the opening's credits' banners are not where the game has them");
_Static_assert(__builtin_offsetof(__typeof__(opening), credit_index) == 0x1e7a,
               "the opening's credit shown is not where the game has it");
_Static_assert(__builtin_offsetof(__typeof__(opening), source_rect) == 0x552,
               "the opening's areas of the ship are not where the game has them");
_Static_assert(__builtin_offsetof(__typeof__(opening), skip) == 0x56a,
               "the opening's note of a skip is not where the game has it");

extern void Opening_DoMonsters(void *opening);
extern void Opening_UnDoMonsters(void *opening);
extern void Opening_RefreshUpdatePort(void *opening);

static struct {
    AnimEvent events[MONSTER_EVENTS];
    MonsterSlot slots[MONSTER_SLOTS];
} __attribute__((packed)) monsters;

static void set_up_opening(void)
{
    read_exactly(&monsters, sizeof monsters);
    __builtin_memset(&opening, 0, sizeof opening);
    opening.port1.win = (void *)drawn.surface;
    opening.monster_events = monsters.events;
    __builtin_memcpy(opening.monster_slots, monsters.slots, sizeof monsters.slots);
    opening.scroll = drawn.numbers[0];
    number_pictures(opening.timed_monster, 8, 0x100);
    number_pictures(opening.monster1, 0xd, 0x200);
    number_pictures(opening.monster2, 0x10, 0x300);
    number_pictures(opening.monster3, 0xe, 0x400);
    number_pictures(opening.monster4, 0x16, 0x500);
    number_pictures(opening.monster5, 0xb, 0x600);
    number_pictures(opening.monster6, 0xd, 0x700);
}

static void draw_Opening_DoMonsters(void)
{
    set_up_opening();
    Opening_DoMonsters(&opening);
    write_exactly(opening.monster_slots, sizeof opening.monster_slots);
}
static void run_Opening_DoMonsters_cases(void) { run_drawn_cases(draw_Opening_DoMonsters); }

static void draw_Opening_UnDoMonsters(void)
{
    set_up_opening();
    Opening_UnDoMonsters(&opening);
    write_exactly(opening.monster_slots, sizeof opening.monster_slots);
}
static void run_Opening_UnDoMonsters_cases(void) { run_drawn_cases(draw_Opening_UnDoMonsters); }

/* Opening_RefreshUpdatePort
 * The opening's own port is on the case's window and its scene on the case's surface. The
 * music group stands in for the disc player, which answers that a track is playing. The
 * game's disc is in the drive and no other disc is.
 * numbers: the scroll, the ship's place across and down, whether there is a ship (its
 *          picture is SHIP_PICTURE), whether the tune has been played and whether tunes
 *          are played
 * answer: the last track played and whether the game's disc is noted as in the drive;
 *         before it, how many tracks were played (16-bit) */
#define SHIP_PICTURE 0x800

extern int g_sound_music;
extern int g_cd_is_game_disc;
extern int g_cd_wrong_disc;
extern i16 tracks_played;
extern i16 last_track_played;

static Sprite ship;

static void set_up_refreshed_opening(void)
{
    __builtin_memset(&opening, 0, sizeof opening);
    ((GRPort *)&opening)->win = (void *)drawn.window;
    opening.port1.win = (void *)drawn.surface;
    opening.scroll = drawn.numbers[0];
    opening.ship_x = drawn.numbers[1];
    opening.ship_y = drawn.numbers[2];
    number_pictures(&ship, 1, SHIP_PICTURE);
    opening.ship_sprite = drawn.numbers[3] ? &ship : 0;
    opening.sound_played = (char)drawn.numbers[4];
    g_sound_music = drawn.numbers[5];
    g_cd_is_game_disc = 1;
    g_cd_wrong_disc = 0;
    tracks_played = 0;
    last_track_played = 0;
}

static void write_tracks_played(void)
{
    write_i16(tracks_played);
    drawn_result = last_track_played;
    second_drawn_result = g_cd_is_game_disc;
}

static void draw_Opening_RefreshUpdatePort(void)
{
    set_up_refreshed_opening();
    Opening_RefreshUpdatePort(&opening);
    write_tracks_played();
}
static void run_Opening_RefreshUpdatePort_cases(void)
{
    run_drawn_cases(draw_Opening_RefreshUpdatePort);
}

/* Opening_DoPan
 * The window's dialog part is on the case's window and the scene on the case's surface.
 * numbers: the scroll and the opening's state
 * answer: the scroll afterwards */
extern void Opening_DoPan(void *opening);

static void draw_Opening_DoPan(void)
{
    __builtin_memset(&opening, 0, sizeof opening);
    ((Screen *)((char *)&opening + PORT_DIALOG_BASE))->win = (void *)drawn.window;
    opening.port1.win = (void *)drawn.surface;
    opening.scroll = drawn.numbers[0];
    opening.state = drawn.numbers[1];
    Opening_DoPan(&opening);
    drawn_result = opening.scroll;
}
static void run_Opening_DoPan_cases(void) { run_drawn_cases(draw_Opening_DoPan); }

/* Opening_UnDoShip
 * The scene is on the case's window and what is behind the ship on the case's surface.
 * more: the area of what is behind the ship, then the ship's area on the scene */
extern void Opening_UnDoShip(void *opening);
static void set_area(RECT *area, const i16 *edges);

static void draw_Opening_UnDoShip(void)
{
    __builtin_memset(&opening, 0, sizeof opening);
    opening.port1.win = (void *)drawn.window;
    opening.port2.win = (void *)drawn.surface;
    set_area(&opening.source_rect, drawn.more);
    set_area(&opening.dest_rect, drawn.more + 4);
    Opening_UnDoShip(&opening);
}
static void run_Opening_UnDoShip_cases(void) { run_drawn_cases(draw_Opening_UnDoShip); }

/* Opening_DoCredits, Opening_UnDoCredits
 * The opening's own port is on the case's window, its dialog part on the case's window with
 * each bit of CREDITS_SCREEN_BITS turned over, and its scene on the case's surface. Each
 * banner is numbered from CREDIT_BANNER_PICTURE.
 * numbers: the scroll, the credit counted to and whether it is shown
 * more: CREDIT_CUES credits' start and end
 * answer: the credit counted to and whether it is shown, afterwards */
#define CREDIT_CUES 5
#define CREDIT_BANNER_PICTURE 0x900
#define CREDITS_SCREEN_BITS 0x10101u

extern void Opening_DoCredits(void *opening);
extern void Opening_UnDoCredits(void *opening);

static void show_credits(void (*show)(void *opening))
{
    static CreditCue cues[CREDIT_CUES];

    __builtin_memcpy(cues, drawn.more, sizeof cues);
    __builtin_memset(&opening, 0, sizeof opening);
    ((GRPort *)&opening)->win = (void *)drawn.window;
    ((Screen *)((char *)&opening + PORT_DIALOG_BASE))->win =
        (void *)(drawn.window ^ CREDITS_SCREEN_BITS);
    opening.port1.win = (void *)drawn.surface;
    opening.credit_times = cues;
    number_pictures(opening.credit_banners, CREDIT_BANNERS, CREDIT_BANNER_PICTURE);
    opening.scroll = drawn.numbers[0];
    opening.credit_index = drawn.numbers[1];
    opening.credit_shown = (char)drawn.numbers[2];
    show(&opening);
    drawn_result = opening.credit_index;
    second_drawn_result = opening.credit_shown;
}

static void draw_Opening_DoCredits(void) { show_credits(Opening_DoCredits); }
static void run_Opening_DoCredits_cases(void) { run_drawn_cases(draw_Opening_DoCredits); }
static void draw_Opening_UnDoCredits(void) { show_credits(Opening_UnDoCredits); }
static void run_Opening_UnDoCredits_cases(void) { run_drawn_cases(draw_Opening_UnDoCredits); }

/* Opening_DoShip
 * As for the credits, with the window as wide as the case's port and what is behind the
 * ship on the case's surface with each bit of
 * BEHIND_SHIP_BITS turned over. The ship's frames are shaped by shape_ship_frames, each
 * table numbered from its own base, and the logo is LOGO_PICTURE. The disc player is as
 * for Opening_RefreshUpdatePort, with tunes played, and the game's random numbers start
 * from the case's window.
 * numbers: the scroll, the frame, the state, whether the tune has been played, and where
 *          the ship stops, across and down
 * more: SHIP_PLACES places of the ship's path, across and down; the deadline and the ticks
 *       the clock gives, each as its low and high halves
 * answer: the game's random numbers (32-bit), how many tracks were played, the frame, the
 *         state, where the ship was drawn and where it stops, across and down, whether the
 *         tune has been played and whether the opening is done, the number of the ship's
 *         picture last drawn or -1, the areas of what is behind the ship and of the ship
 *         (16-bit each) and the deadline (32-bit); then the last track played and whether
 *         the game's disc is in the drive */
#define SHIP_PLACES 3
#define BEHIND_SHIP_BITS 0x20202u
#define SAILING_PICTURE 0xa00
#define STOPPING_PICTURE 0xb00
#define ANCHORED_PICTURE 0xc00
#define LOGO_PICTURE 0xd00

extern void Opening_DoShip(void *opening);

/* Each frame is 10 to 14 wide and 6 to 8 high, with its hot spot -1 to 2 across and 0 to 2
 * down. */
static void shape_ship_frames(Sprite *frames, int count, int first_number)
{
    int frame;

    number_pictures(frames, count, first_number);
    for (frame = 0; frame < count; frame++) {
        frames[frame].bounds.right = (i16)(first_number + frame + 10 + frame % 5);
        frames[frame].bounds.bottom = (i16)(6 + frame % 3);
        frames[frame].area.right = (i16)(frame % 4 - 1);
        frames[frame].area.bottom = (i16)(frame % 3);
    }
}

static i32 joined_halves(const i16 *halves)
{
    return (i32)((u32)(unsigned short)halves[0] | (u32)(unsigned short)halves[1] << 16);
}

static void write_area(const RECT *area);

/* Everything of the ship's but the numbers, on an opening already cleared. */
static void set_up_the_ship(void)
{
    static Point path[SHIP_PLACES];

    __builtin_memcpy(path, drawn.more, sizeof path);
    ((GRPort *)&opening)->win = (void *)drawn.window;
    ((GRPort *)&opening)->w = drawn.port_width;
    ((Screen *)((char *)&opening + PORT_DIALOG_BASE))->win =
        (void *)(drawn.window ^ CREDITS_SCREEN_BITS);
    opening.port1.win = (void *)drawn.surface;
    opening.port2.win = (void *)(drawn.surface ^ BEHIND_SHIP_BITS);
    opening.ship_path = path;
    shape_ship_frames(opening.ship_state0, 8, SAILING_PICTURE);
    shape_ship_frames(opening.ship_state1, 0x12, STOPPING_PICTURE);
    shape_ship_frames(opening.ship_state2, 0x36, ANCHORED_PICTURE);
    number_pictures(&opening.logo, 1, LOGO_PICTURE);
    opening.deadline = joined_halves(drawn.more + 2 * SHIP_PLACES);
    ticks_to_report = joined_halves(drawn.more + 2 * SHIP_PLACES + 2);
    generator_state = drawn.window;
    g_sound_music = 1;
    g_sound_event_music = 0;
    g_sound_effects = 0;
    g_cd_is_game_disc = 1;
    g_cd_wrong_disc = 0;
    tracks_played = 0;
    last_track_played = 0;
}

static void write_the_ship(void)
{
    write_generator_state();
    write_i16(tracks_played);
    write_i16(opening.frame);
    write_i16(opening.state);
    write_i16(opening.ship_x);
    write_i16(opening.ship_y);
    write_i16(opening.sprite_x);
    write_i16(opening.sprite_y);
    write_i16(opening.sound_played);
    write_i16(opening.sequence_done);
    write_i16(opening.ship_sprite != 0 ? opening.ship_sprite->bounds.left : -1);
    write_area(&opening.source_rect);
    write_area(&opening.dest_rect);
    write_exactly(&opening.deadline, sizeof opening.deadline);
    drawn_result = last_track_played;
    second_drawn_result = g_cd_is_game_disc;
}

static void draw_Opening_DoShip(void)
{
    __builtin_memset(&opening, 0, sizeof opening);
    set_up_the_ship();
    opening.scroll = drawn.numbers[0];
    opening.frame = drawn.numbers[1];
    opening.state = drawn.numbers[2];
    opening.sound_played = (char)drawn.numbers[3];
    opening.sprite_x = drawn.numbers[4];
    opening.sprite_y = drawn.numbers[5];
    Opening_DoShip(&opening);
    write_the_ship();
}
static void run_Opening_DoShip_cases(void) { run_drawn_cases(draw_Opening_DoShip); }

/* Opening_TimerProc
 * Each case is followed by its creatures, as for Opening_DoMonsters, and the opening is set
 * up as for the creatures, the credits and the ship together; the credits are
 * TICK_CREDIT_CUES and the ship stops at SHIP_STOPPED_AT.
 * inside: whether there is an opening, then nothing the routine reads
 * numbers: the scroll, the frame, the state, the skip asked for, the credit counted to and
 *          whether it is shown
 * more: as for Opening_DoShip
 * answer: the creatures' slots; what Opening_DoShip's runner writes; then the scroll, the
 *         skip, the credit counted to and whether it is shown (16-bit each) */
#define SHIP_STOPPED_AT_X 0x30
#define SHIP_STOPPED_AT_Y 0x50

extern void Opening_TimerProc(void);
extern void *g_opening;

static CreditCue tick_credit_cues[CREDIT_CUES] = {
    {0, 2}, {0x10d, 0x10f}, {3, 5}, {-1, 0x10}, {0x132, -1},
};

static void draw_Opening_TimerProc(void)
{
    set_up_opening();
    set_up_the_ship();
    opening.credit_times = tick_credit_cues;
    number_pictures(opening.credit_banners, CREDIT_BANNERS, CREDIT_BANNER_PICTURE);
    opening.frame = drawn.numbers[1];
    opening.state = drawn.numbers[2];
    opening.skip = (char)drawn.numbers[3];
    opening.credit_index = drawn.numbers[4];
    opening.credit_shown = (char)drawn.numbers[5];
    opening.sprite_x = SHIP_STOPPED_AT_X;
    opening.sprite_y = SHIP_STOPPED_AT_Y;
    g_opening = drawn.inside[0] ? &opening : 0;
    Opening_TimerProc();
    write_exactly(opening.monster_slots, sizeof opening.monster_slots);
    write_the_ship();
    write_i16(opening.scroll);
    write_i16(opening.skip);
    write_i16(opening.credit_index);
    write_i16(opening.credit_shown);
}
static void run_Opening_TimerProc_cases(void) { run_drawn_cases(draw_Opening_TimerProc); }

/* Opening_OpeningKeys, Opening_OpeningMouse
 * As for Opening_RefreshUpdatePort, the opening being the game's.
 * more: the opening's state
 * answer: as for Opening_RefreshUpdatePort, with whether the opening is skipped and
 *         whether it has ended written after how many tracks were played */
extern void Opening_OpeningKeys(void);
extern void Opening_OpeningMouse(void);
__attribute__((weak)) void *g_opening;

static void answer_the_opening(void (*answer)(void))
{
    set_up_refreshed_opening();
    opening.state = drawn.more[0];
    g_opening = &opening;
    answer();
    write_tracks_played();
    write_exactly(&opening.skip, 1);
    write_exactly(&opening.sequence_done, 1);
}

static void draw_Opening_OpeningKeys(void) { answer_the_opening(Opening_OpeningKeys); }
static void run_Opening_OpeningKeys_cases(void) { run_drawn_cases(draw_Opening_OpeningKeys); }

static void draw_Opening_OpeningMouse(void) { answer_the_opening(Opening_OpeningMouse); }
static void run_Opening_OpeningMouse_cases(void) { run_drawn_cases(draw_Opening_OpeningMouse); }

/* DrawSpriteSquare, RedrawSpriteSquare
 * The popup is current. It was drawn on the case's surface and its window is on the case's
 * window. Its current picture has a neighbour before it, after it, both or neither, which
 * is the same other picture.
 * numbers: the popup's answer; the four edges of the current picture's area; whether it
 *          has a picture before it (1) and after it (2)
 * more: the system's windows of the popup's HIGHLIGHT_REGIONS regions; the colour of the
 *       game's text */
#define HIGHLIGHT_REGIONS 8
#define PICTURE_BEFORE 1
#define PICTURE_AFTER 2

extern void DrawSpriteSquare(void);
extern void RedrawSpriteSquare(void);

static SRegion highlight_regions[HIGHLIGHT_REGIONS];
static struct oracle_picture highlighted_picture;
static struct oracle_picture neighbouring_picture;
static GRPort highlighted_window;

__attribute__((weak)) void InflateRect(RECT *area, int across, int down)
{
    area->left -= across;
    area->right += across;
    area->top -= down;
    area->bottom += down;
}

/* The popup's regions and the colour of the game's text, from the case's more numbers. */
static void set_up_popup_regions(void)
{
    int region;

    __builtin_memset(highlight_regions, 0, sizeof highlight_regions);
    for (region = 0; region < HIGHLIGHT_REGIONS; region++)
        highlight_regions[region].hwnd = drawn.more[region];
    popup.regions = highlight_regions;
    g_cur_dialog = &popup;
    g_text_colour = (unsigned char)drawn.more[HIGHLIGHT_REGIONS];
}

static void set_up_highlighted_popup(void)
{
    __builtin_memset(&popup, 0, sizeof popup);
    __builtin_memset(&highlighted_picture, 0, sizeof highlighted_picture);
    popup.port.win = (void *)drawn.surface;
    highlighted_window.win = (void *)drawn.window;
    popup.win = &highlighted_window;
    popup.result = drawn.numbers[0];
    highlighted_picture.area.left = drawn.numbers[1];
    highlighted_picture.area.top = drawn.numbers[2];
    highlighted_picture.area.right = drawn.numbers[3];
    highlighted_picture.area.bottom = drawn.numbers[4];
    if (drawn.numbers[5] & PICTURE_BEFORE)
        highlighted_picture.previous = &neighbouring_picture;
    if (drawn.numbers[5] & PICTURE_AFTER)
        highlighted_picture.next = &neighbouring_picture;
    popup.cur_sprite = (struct PopupSprite *)&highlighted_picture;
    set_up_popup_regions();
}

static void draw_DrawSpriteSquare(void)
{
    set_up_highlighted_popup();
    DrawSpriteSquare();
}
static void run_DrawSpriteSquare_cases(void) { run_drawn_cases(draw_DrawSpriteSquare); }

/* key_click
 * The popup's window is the window drawn on, its port's bounds the port's width across and
 * KEYED_WINDOW_HEIGHT down; its modal loop runs, and MODAL_WINDOW is the modal window. Its saved port is on SAVED_SURFACE. It has as many pictures as the case
 * says, linked as Popup_sprite links them, picture k with the id KEYED_PICTURE_IDS[k] and
 * an area KEYED_PICTURE_SPACING across from the one before.
 * numbers: the popup's answer; the key; how many pictures; which is current; how many
 *          items the popup has; how far across the first picture's area starts
 * more: as for DrawSpriteSquare
 * answer: the popup's answer and which picture is current, -1 for none; before them, the
 *         popup's flags, whether its loop runs (16-bit each) and the modal window (32-bit) */
#define KEYED_PICTURES 5
#define KEYED_PICTURE_SPACING 0x20
#define KEYED_PICTURE_TOP 5
#define KEYED_PICTURE_SIZE 0x18
#define SAVED_SURFACE 0x5afe
#define MODAL_WINDOW 0x4d2
#define KEYED_WINDOW_HEIGHT 0x1e0

extern void key_click(int key);

static struct oracle_picture keyed_pictures[KEYED_PICTURES];
static const i16 keyed_picture_ids[KEYED_PICTURES] = {3, 1, 5, 2, 4};

static void set_up_keyed_pictures(int count, int current, int first_left)
{
    int k;

    __builtin_memset(keyed_pictures, 0, sizeof keyed_pictures);
    for (k = 0; k < count; k++) {
        struct oracle_picture *picture = &keyed_pictures[k];

        picture->id = keyed_picture_ids[k];
        picture->area.left = first_left + k * KEYED_PICTURE_SPACING;
        picture->area.top = KEYED_PICTURE_TOP;
        picture->area.right = picture->area.left + KEYED_PICTURE_SIZE;
        picture->area.bottom = KEYED_PICTURE_TOP + KEYED_PICTURE_SIZE;
        picture->next = k + 1 < count ? &keyed_pictures[k + 1] : 0;
        picture->previous = k > 0 ? &keyed_pictures[k - 1] : &keyed_pictures[count - 1];
    }
    if (count > 0) {
        popup.sprites = (struct PopupSprite *)&keyed_pictures[0];
        popup.first_sprite = popup.sprites;
        popup.cur_sprite = (struct PopupSprite *)&keyed_pictures[current];
    }
}

static EventWin *set_up_keyed_popup(void)
{
    EventWin *window = (EventWin *)(drawn_window + PORT_DIALOG_BASE);
    GRPort *port = (GRPort *)drawn_window;

    __builtin_memset(&popup, 0, sizeof popup);
    SetRect(&port->bounds, 0, 0, drawn.port_width, KEYED_WINDOW_HEIGHT);
    popup.win = drawn_window;
    popup.port.win = (void *)SAVED_SURFACE;
    popup.result = drawn.numbers[0];
    popup.n_items = drawn.numbers[4];
    window->running = 1;
    g_modal_win = (EventWin *)MODAL_WINDOW;
    set_up_keyed_pictures(drawn.numbers[2], drawn.numbers[3], drawn.numbers[5]);
    set_up_popup_regions();
    return window;
}

static void write_keyed_answer(void)
{
    struct oracle_picture *current = (struct oracle_picture *)popup.cur_sprite;

    drawn_result = popup.result;
    second_drawn_result = current != 0 ? (i16)(current - keyed_pictures) : -1;
}

static void draw_key_click(void)
{
    EventWin *window = set_up_keyed_popup();
    far_ref modal_window;

    key_click(drawn.numbers[1]);
    modal_window = (far_ref)g_modal_win;
    write_i16(popup.flags);
    write_i16(window->running);
    write_exactly(&modal_window, sizeof modal_window);
    write_keyed_answer();
}
static void run_key_click_cases(void) { run_drawn_cases(draw_key_click); }

/* sprite_click
 * The popup is set up as for key_click.
 * numbers: as for key_click, but the second is the id of the region clicked
 * more: as for DrawSpriteSquare
 * answer: the popup's answer and which picture is current, -1 for none */
extern void sprite_click(int id);

static void draw_sprite_click(void)
{
    set_up_keyed_popup();
    sprite_click(drawn.numbers[1]);
    write_keyed_answer();
}
static void run_sprite_click_cases(void) { run_drawn_cases(draw_sprite_click); }

/* radio_double_click
 * The popup's window is the window drawn on, its modal loop runs, and MODAL_WINDOW is the
 * modal window. Its items are linked in turn, item k with the id CLICKED_ITEM_IDS[k].
 * numbers: how many items; the position clicked; whether the popup is current; its answer
 * answer: the popup's answer and flags; before them, whether its loop runs (16-bit) and the
 *         modal window (32-bit) */
#define CLICKED_ITEMS 5

extern void radio_double_click(int unused, int position);

static PopupItem clicked_items[CLICKED_ITEMS];
static const i16 clicked_item_ids[CLICKED_ITEMS] = {7, -1, 0, 0x7fff, 2};

static void draw_radio_double_click(void)
{
    EventWin *window = (EventWin *)(drawn_window + PORT_DIALOG_BASE);
    int count = drawn.numbers[0];
    far_ref modal_window;
    int k;

    __builtin_memset(&popup, 0, sizeof popup);
    __builtin_memset(clicked_items, 0, sizeof clicked_items);
    for (k = 0; k < count; k++) {
        clicked_items[k].id = clicked_item_ids[k];
        clicked_items[k].next = k + 1 < count ? &clicked_items[k + 1] : 0;
    }
    popup.items = count > 0 ? (struct PopupItem *)&clicked_items[0] : 0;
    popup.win = drawn_window;
    popup.result = drawn.numbers[3];
    window->running = 1;
    g_modal_win = (EventWin *)MODAL_WINDOW;
    g_cur_dialog = drawn.numbers[2] ? &popup : 0;
    radio_double_click(0, drawn.numbers[1]);
    modal_window = (far_ref)g_modal_win;
    write_i16(window->running);
    write_exactly(&modal_window, sizeof modal_window);
    drawn_result = popup.result;
    second_drawn_result = popup.flags;
}
static void run_radio_double_click_cases(void) { run_drawn_cases(draw_radio_double_click); }

/* button_click
 * As for radio_double_click, the popup's items being as many as it says it has, up to
 * CLICKED_ITEMS, or UNCOUNTED_ITEMS where it says it has none; its radio buttons choose
 * the case's item.
 * numbers: the button's id; how many of its own buttons the popup has; how many pictures
 *          and items it has; its flags; the item its radio buttons choose
 * more: what each of its BUTTON_SLOTS own buttons does; whether the popup is current;
 *       whether it has radio buttons; its answer; the other button it was answered with
 * answer: the popup's answer and flags; before them, the other button it was answered
 *         with, whether its loop runs (16-bit each) and the modal window (32-bit) */
#define BUTTON_SLOTS 6
#define UNCOUNTED_ITEMS 3

extern void button_click(int id);

static SRadioSet clicked_radios;

static void draw_button_click(void)
{
    EventWin *window = (EventWin *)(drawn_window + PORT_DIALOG_BASE);
    int count = drawn.numbers[3] == 0               ? UNCOUNTED_ITEMS
                : drawn.numbers[3] < CLICKED_ITEMS ? drawn.numbers[3]
                                                   : CLICKED_ITEMS;
    far_ref modal_window;
    int k;

    __builtin_memset(&popup, 0, sizeof popup);
    __builtin_memset(clicked_items, 0, sizeof clicked_items);
    for (k = 0; k < count; k++) {
        clicked_items[k].id = clicked_item_ids[k];
        clicked_items[k].next = k + 1 < count ? &clicked_items[k + 1] : 0;
    }
    popup.items = count > 0 ? (struct PopupItem *)&clicked_items[0] : 0;
    popup.n_buttons = drawn.numbers[1];
    popup.n_sprites = drawn.numbers[2];
    popup.n_items = drawn.numbers[3];
    popup.flags = drawn.numbers[4];
    __builtin_memset(&clicked_radios, 0, sizeof clicked_radios);
    clicked_radios.cur_item = drawn.numbers[5];
    for (k = 0; k < BUTTON_SLOTS; k++)
        popup.btn[k].cmd = drawn.more[k];
    popup.radios = drawn.more[BUTTON_SLOTS + 1] ? &clicked_radios : 0;
    popup.result = drawn.more[BUTTON_SLOTS + 2];
    popup.extra_button = drawn.more[BUTTON_SLOTS + 3];
    popup.win = drawn_window;
    window->running = 1;
    g_modal_win = (EventWin *)MODAL_WINDOW;
    g_cur_dialog = drawn.more[BUTTON_SLOTS] ? &popup : 0;
    button_click(drawn.numbers[0]);
    modal_window = (far_ref)g_modal_win;
    write_i16(popup.extra_button);
    write_i16(window->running);
    write_exactly(&modal_window, sizeof modal_window);
    drawn_result = popup.result;
    second_drawn_result = popup.flags;
}
static void run_button_click_cases(void) { run_drawn_cases(draw_button_click); }

/* Popup_make_controls
 * case:   as for Popup_compute_size, then how many more items the popup is given after its
 *         pictures, each MORE_ITEM_TEXT (16-bit). The popup is sized, then given its window
 *         over the main window, whose system window is MADE_CONTROLS_OWNER, then its
 *         controls. The fonts its controls are written in are FONT_BEFORE_MAKING before.
 * answer: the popup's flags and count of items, whether it is the current popup and
 *         whether each of the fonts of check boxes, buttons, edit boxes and the default is
 *         the popup's (16-bit each); for each of CHAIN_LIMIT controls along the chain of
 *         its window's dialog part, in turn: its name, kind, id, whether its window is the
 *         dialog part, its area's edges, its handle, whether it takes the keyboard first,
 *         its key, where the key's letter is, then MADE_PART_NUMBERS numbers of its own
 *         kind's part, nought past the chain's end; the names of the OK and Cancel buttons
 *         and whether the keys move between the controls (16-bit each); each item's text,
 *         ITEM_TEXT_BYTES of it, for SCRIPT_STEPS items; how many calls on the system were
 *         made (one byte) and the calls.
 * A control's name is NAMED_* and its place among those made together; a routine it calls
 * is named by handler_name. The system's buttons are noted as its check boxes are. */
extern void Popup_make_controls(Popup *popup);
extern void *g_control_font;
extern void *g_button_font;
extern void *g_default_font_ref;
extern void *g_editbox_font;
extern Popup *g_cur_dialog;
extern unsigned (*init_button_listener)(RECT *area, SButton *made_for, const char *title,
                                        int shown);
static unsigned note_button_made(RECT *area, SButton *made_for, const char *title, int shown);

#define MADE_CONTROLS_OWNER 0x0e0e0001u
#define MORE_ITEM_TEXT "x"
#define FIRST_MORE_ITEM_ID 100
#define FONT_BEFORE_MAKING ((void *)0x5a5a5a5a)
#define CHAIN_LIMIT 24
#define MADE_PART_NUMBERS 6
#define ITEM_TEXT_BYTES 16
#define NAMED_LIST_BOX 0x100
#define NAMED_CHECK_BOX 0x200
#define NAMED_RADIO_SET 0x300
#define NAMED_REGION 0x400
#define NAMED_EDIT_BOX 0x500
#define NAMED_BUTTON 0x600
#define NAMED_ELSEWHERE 0x7fff

static int named_among(const void *control, const void *first, int size, int count, int name)
{
    int place;

    for (place = 0; first != 0 && place < count; place++)
        if (control == (const char *)first + place * size)
            return name + place;
    return 0;
}

static int popup_control_name(const void *control)
{
    int name;

    if (control == 0)
        return 0;
    if (control == popup.listbox)
        return NAMED_LIST_BOX;
    if (control == popup.radios)
        return NAMED_RADIO_SET;
    if ((name = named_among(control, popup.checks, sizeof(SCheckBox), popup.n_items,
                            NAMED_CHECK_BOX)) != 0
        || (name = named_among(control, popup.regions, sizeof(SRegion), popup.n_sprites,
                               NAMED_REGION)) != 0
        || (name = named_among(control, popup.edit_boxes, sizeof(SEditBox), popup.n_edits,
                               NAMED_EDIT_BOX)) != 0
        || (name = named_among(control, popup.buttons, sizeof(SButton),
                               popup.n_buttons + popup.n_extra, NAMED_BUTTON)) != 0)
        return name;
    return NAMED_ELSEWHERE;
}

static int handler_name(intptr_t handler)
{
    if (handler == 0)
        return 0;
    if (handler == (intptr_t)radio_double_click)
        return 1;
    if (handler == (intptr_t)sprite_click)
        return 2;
    if (handler == (intptr_t)button_click)
        return 3;
    return 9;
}

static void write_made_part(int name, const DlgControl *control)
{
    i16 numbers[MADE_PART_NUMBERS] = { 0 };

    switch (name & 0xff00) {
    case NAMED_LIST_BOX:
        numbers[0] = ((const SListBox *)control)->count;
        break;
    case NAMED_CHECK_BOX: {
        const SCheckBox *check_box = (const SCheckBox *)control;

        numbers[0] = handler_name(check_box->on_change);
        numbers[1] = check_box->checked;
        numbers[2] = check_box->enabled;
        break;
    }
    case NAMED_RADIO_SET: {
        const SRadioSet *radios = (const SRadioSet *)control;

        numbers[0] = handler_name(radios->on_change);
        numbers[1] = handler_name(radios->on_dblclk);
        numbers[2] = handler_name(radios->on_rbutton_down);
        numbers[3] = radios->count;
        numbers[4] = radios->cols;
        numbers[5] = radios->cur_item;
        break;
    }
    case NAMED_REGION: {
        const SRegion *region = (const SRegion *)control;

        numbers[0] = handler_name(region->on_enter);
        numbers[1] = handler_name(region->on_leave);
        numbers[2] = handler_name(region->on_click);
        numbers[3] = handler_name(region->on_press);
        numbers[4] = handler_name(region->on_dblclk);
        break;
    }
    case NAMED_EDIT_BOX: {
        const SEditBox *edit_box = (const SEditBox *)control;

        numbers[0] = handler_name(edit_box->on_change);
        numbers[1] = handler_name(edit_box->key_filter);
        numbers[2] = edit_box->multiline;
        break;
    }
    case NAMED_BUTTON: {
        const SButton *button = (const SButton *)control;

        numbers[0] = button->enabled;
        numbers[1] = handler_name(button->action);
        numbers[2] = button->colour;
        break;
    }
    }
    write_exactly(numbers, sizeof numbers);
}

static void write_made_controls(void)
{
    DialogWin *dialog = (DialogWin *)((char *)popup.win + PORT_DIALOG_BASE);
    const DlgControl *control = dialog->first_ctl;
    PopupItem *item = popup.items;
    int place;

    write_i16(popup.flags);
    write_i16(popup.n_items);
    write_i16(g_cur_dialog == &popup);
    write_i16(g_control_font == (void *)popup.font);
    write_i16(g_button_font == (void *)popup.font);
    write_i16(g_editbox_font == (void *)popup.font);
    write_i16(g_default_font_ref == (void *)popup.font);
    for (place = 0; place < CHAIN_LIMIT; place++) {
        int name = popup_control_name(control);
        const i16 numbers[] = {
            name,
            control ? control->kind : 0,
            control ? control->id : 0,
            control ? control->win == (void *)dialog : 0,
            control ? control->rect.left : 0,
            control ? control->rect.top : 0,
            control ? control->rect.right : 0,
            control ? control->rect.bottom : 0,
            control ? control->hwnd : 0,
            control ? control->initial_focus : 0,
            control ? control->hotkey : 0,
            control ? control->hotkey_pos : 0,
        };

        write_exactly(numbers, sizeof numbers);
        write_made_part(name, control);
        if (control != 0)
            control = control->next;
    }
    write_i16(popup_control_name(dialog->ok_btn));
    write_i16(popup_control_name(dialog->cancel_btn));
    write_i16(dialog->keyboard_nav);
    for (place = 0; place < SCRIPT_STEPS; place++) {
        char text[ITEM_TEXT_BYTES] = { 0 };

        if (item != 0) {
            __builtin_strncpy(text, item->text, ITEM_TEXT_BYTES);
            item = item->next;
        }
        write_exactly(text, sizeof text);
    }
}

static void run_make_controls_cases(void)
{
    struct popup_script script;
    struct size_layout layout;
    i16 more_items;
    int step;

    picture_width_of = frame_picture_width;
    picture_height_of = frame_picture_height;
    while (read_popup_script(&script) && read_exactly(&layout, sizeof layout)
           && read_exactly(&more_items, sizeof more_items)) {
        for (step = 0; step < SCRIPT_STEPS; step++)
            run_popup_step(&script.steps[step]);
        set_up_sized_popup(&layout);
        for (step = 0; step < more_items; step++)
            Popup_item(&popup, MORE_ITEM_TEXT, FIRST_MORE_ITEM_ID + step);
        Popup_compute_size(&popup);
        __builtin_memset(&g_main_win, 0, sizeof g_main_win);
        ((Screen *)&g_main_win)->win = (void *)MADE_CONTROLS_OWNER;
        g_backdrop_win = 0;
        g_popup_owner = (EventWin *)&g_main_win;
        popup.win = 0;
        Popup_make_window(&popup);
        g_control_font = g_button_font = g_default_font_ref = g_editbox_font = FONT_BEFORE_MAKING;
        g_cur_dialog = 0;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        init_button_listener = note_button_made;
        Popup_make_controls(&popup);
        init_button_listener = 0;
        write_made_controls();
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
        g_cur_dialog = 0;
        popup.win = 0;
        popup.listbox = 0;
        popup.checks = 0;
        popup.radios = 0;
        popup.regions = 0;
        popup.edit_boxes = 0;
        popup.buttons = 0;
        width_of_a_letter = 0;
    }
    picture_width_of = 0;
    picture_height_of = 0;
}

/* Popup_close
 * case:   as for Popup_make_controls, then how the popup is closed (16-bit): CLOSED_ONCE;
 *         CLOSED_IN_A_WINDOW_NOT_ITS_OWN, its flags first marking its window as one it was
 *         given, which it does not let go of; CLOSED_TWICE; or CLOSED_BEFORE_SHOWN, without
 *         its window or controls made.
 *         The controls along its window's chain are given system windows from
 *         FIRST_NUMBERED_CONTROL_WINDOW up, in turn, before it is closed.
 * answer: the popup's flags; whether it still has its window, radio buttons, check boxes,
 *         edit boxes, buttons, list and pictures' regions; whether it is the current popup;
 *         the name, as Popup_make_controls's are, of the first control along the chain of
 *         the window it still has, nought without one (16-bit each); how many calls on the
 *         system were made (one byte) and the calls. */
extern void Popup_close(Popup *popup);
extern unsigned char unlocks_asked;
extern unsigned char heap_block_unlocks_asked;

#define CLOSED_ONCE 0
#define CLOSED_IN_A_WINDOW_NOT_ITS_OWN 1
#define CLOSED_TWICE 2
#define CLOSED_BEFORE_SHOWN 3
#define WINDOW_NOT_ITS_OWN 0x10
#define FIRST_NUMBERED_CONTROL_WINDOW 0x700

static DialogWin *popup_dialog(void)
{
    return (DialogWin *)((char *)popup.win + PORT_DIALOG_BASE);
}

static void number_control_windows(void)
{
    DlgControl *control;
    int window = FIRST_NUMBERED_CONTROL_WINDOW;

    for (control = popup_dialog()->first_ctl; control != 0; control = control->next)
        control->hwnd = window++;
}

/* The name the control was given while the popup was as `shown`; it may be let go of. */
static int name_as_shown(const Popup *shown, const void *control)
{
    Popup closed = popup;
    int name;

    popup = *shown;
    name = popup_control_name(control);
    popup = closed;
    return name;
}

static void run_popup_close_cases(void)
{
    struct popup_script script;
    struct size_layout layout;
    i16 more_items;
    i16 how;
    Popup shown;
    int step;

    picture_width_of = frame_picture_width;
    picture_height_of = frame_picture_height;
    while (read_popup_script(&script) && read_exactly(&layout, sizeof layout)
           && read_exactly(&more_items, sizeof more_items) && read_exactly(&how, sizeof how)) {
        for (step = 0; step < SCRIPT_STEPS; step++)
            run_popup_step(&script.steps[step]);
        set_up_sized_popup(&layout);
        for (step = 0; step < more_items; step++)
            Popup_item(&popup, MORE_ITEM_TEXT, FIRST_MORE_ITEM_ID + step);
        Popup_compute_size(&popup);
        __builtin_memset(&g_main_win, 0, sizeof g_main_win);
        ((Screen *)&g_main_win)->win = (void *)MADE_CONTROLS_OWNER;
        g_backdrop_win = 0;
        g_popup_owner = (EventWin *)&g_main_win;
        popup.win = 0;
        g_cur_dialog = 0;
        if (how != CLOSED_BEFORE_SHOWN) {
            Popup_make_window(&popup);
            init_button_listener = note_button_made;
            Popup_make_controls(&popup);
            init_button_listener = 0;
            number_control_windows();
        }
        shown = popup;
        if (how == CLOSED_IN_A_WINDOW_NOT_ITS_OWN)
            popup.flags |= WINDOW_NOT_ITS_OWN;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        unlocks_asked = 0;
        heap_block_unlocks_asked = 0;
        Popup_close(&popup);
        if (how == CLOSED_TWICE)
            Popup_close(&popup);
        write_i16(popup.flags);
        write_i16(popup.win != 0);
        write_i16(popup.radios != 0);
        write_i16(popup.checks != 0);
        write_i16(popup.edit_boxes != 0);
        write_i16(popup.buttons != 0);
        write_i16(popup.listbox != 0);
        write_i16(popup.regions != 0);
        write_i16(g_cur_dialog == &popup);
        write_i16(popup.win != 0 ? name_as_shown(&shown, popup_dialog()->first_ctl) : 0);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
        g_cur_dialog = 0;
        popup.win = 0;
        width_of_a_letter = 0;
    }
    picture_width_of = 0;
    picture_height_of = 0;
}

/* Popup_draw
 * case:   as for Popup_make_controls, then how many times the popup is drawn, once or
 *         twice, the second time over the window and controls of the first, and the first
 *         call of the last drawing to be noted, then the popup's text, other and highlight
 *         colours (16-bit each). The popup's window goes over
 *         the main window, whose system window is MADE_CONTROLS_OWNER, and the current
 *         font is the game's log font, which the game never loads. The memory the
 *         system gives a set of radio buttons holds the set's buttons.
 * answer: the popup's flags and answer, which of its pictures is current, counted from
 *         one, nought for none, and whether it is the current popup (16-bit each); the
 *         area of each of PICTURE_SLOTS pictures, nought past its last (16-bit edges); how
 *         many of the last drawing's calls on the system were noted (one byte) and the
 *         calls.
 *
 * port_update
 * case and answer: as for Popup_draw, but the last drawing is port_update's, with no
 * current popup where it is the only one. */
extern void Popup_draw(Popup *popup);
extern void port_update(void);
extern FontRec *g_current_font;

/* Noted as GRPort_String's stand-in notes text, in the current font. */
__attribute__((weak)) void GRPort_String_curfont(GRPort *port, const char *text, int x, int y,
                                                 int align)
{
    GRPort_String(port, (unsigned *)g_current_font, text, x, y, align);
}

static FontRec log_font_never_loaded;

/* The radio buttons the system keeps in the memory it gives a set, each button's window
 * numbered as the port's stand-in numbers it: the memory's handle times RADIO_WINDOW_STEP,
 * plus the button's place. */
#define RADIO_WINDOW_STEP 0x10
#define MOST_RADIO_ITEMS 64

static ListItem radio_items_in_memory[MOST_RADIO_ITEMS];

static void keep_radio_items_in_memory(int handle)
{
    int place;

    for (place = 0; place < MOST_RADIO_ITEMS; place++)
        radio_items_in_memory[place].hwnd = (i16)(handle * RADIO_WINDOW_STEP + place);
    memory_by_handle[handle] = radio_items_in_memory;
}

static int current_picture_number(void)
{
    const struct oracle_picture *picture = (const struct oracle_picture *)popup.sprites;
    int number;

    for (number = 1; picture != 0; number++, picture = picture->next)
        if (picture == (const struct oracle_picture *)popup.cur_sprite)
            return number;
    return 0;
}

static void write_popup_picture_areas(void)
{
    const struct oracle_picture *picture = (const struct oracle_picture *)popup.sprites;
    int place;

    for (place = 0; place < PICTURE_SLOTS; place++) {
        RECT area = { 0 };

        if (picture != 0) {
            area = picture->area;
            picture = picture->next;
        }
        write_i16(area.left);
        write_i16(area.top);
        write_i16(area.right);
        write_i16(area.bottom);
    }
}

/* What a drawn popup's cases share: pictures sized by their frame, the game's log font, the
 * keyboard's owner noted by id, and copies to a port noted. */
static void start_drawing_popups(void)
{
    picture_width_of = frame_picture_width;
    picture_height_of = frame_picture_height;
    g_current_font = &log_font_never_loaded;
    focus_noted_by_id = 1;
    copy_to_port_listener = note_copy_to_port;
}

static void stop_drawing_popups(void)
{
    g_current_font = 0;
    focus_noted_by_id = 0;
    copy_to_port_listener = 0;
    picture_width_of = 0;
    picture_height_of = 0;
}

/* Reads a drawn popup's case as far as its colours, and sets the popup up from it over the
 * main window, with no current popup. */
static int read_drawn_popup(i16 *drawings, i16 *first_call)
{
    struct popup_script script;
    struct size_layout layout;
    i16 more_items;
    i16 colours[3];
    int step;

    if (!(read_popup_script(&script) && read_exactly(&layout, sizeof layout)
          && read_exactly(&more_items, sizeof more_items)
          && read_exactly(drawings, sizeof *drawings)
          && read_exactly(first_call, sizeof *first_call)
          && read_exactly(colours, sizeof colours)))
        return 0;
    for (step = 0; step < SCRIPT_STEPS; step++)
        run_popup_step(&script.steps[step]);
    set_up_sized_popup(&layout);
    for (step = 0; step < more_items; step++)
        Popup_item(&popup, MORE_ITEM_TEXT, FIRST_MORE_ITEM_ID + step);
    popup.text_color = colours[0];
    popup.f94 = colours[1];
    popup.hilite_color = colours[2];
    __builtin_memset(&g_main_win, 0, sizeof g_main_win);
    ((Screen *)&g_main_win)->win = (void *)MADE_CONTROLS_OWNER;
    g_backdrop_win = 0;
    g_popup_owner = (EventWin *)&g_main_win;
    popup.win = 0;
    g_cur_dialog = 0;
    init_button_listener = note_button_made;
    keep_radio_items_in_memory((int)(given.system_answer % MEMORY_HANDLE_COUNT));
    return 1;
}

static void note_from(i16 first_call)
{
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    noting_a_stretch = 1;
    first_call_noted = first_call;
    calls_passed_over = 0;
}

/* Lets go of what a drawn popup was given and made. */
static void forget_drawn_popup(void)
{
    init_button_listener = 0;
    memory_by_handle[given.system_answer % MEMORY_HANDLE_COUNT] = 0;
    g_cur_dialog = 0;
    popup.win = 0;
    popup.listbox = 0;
    popup.checks = 0;
    popup.radios = 0;
    popup.regions = 0;
    popup.edit_boxes = 0;
    popup.buttons = 0;
    width_of_a_letter = 0;
}

/* Draws the popup at each drawing but the last, and at the last calls `last_drawing`. */
static void run_drawn_popup_cases(void (*last_drawing)(void))
{
    i16 drawings;
    i16 first_call;
    int step;

    start_drawing_popups();
    while (read_drawn_popup(&drawings, &first_call)) {
        for (step = 0; step < drawings; step++) {
            note_from(first_call);
            if (step == drawings - 1)
                last_drawing();
            else
                Popup_draw(&popup);
            noting_a_stretch = 0;
        }
        write_i16(popup.flags);
        write_i16(popup.result);
        write_i16(current_picture_number());
        write_i16(g_cur_dialog == &popup);
        write_popup_picture_areas();
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
        forget_drawn_popup();
    }
    stop_drawing_popups();
}

static void draw_the_popup(void) { Popup_draw(&popup); }
static void run_popup_draw_cases(void) { run_drawn_popup_cases(draw_the_popup); }
static void run_port_update_cases(void) { run_drawn_popup_cases(port_update); }

/* Popup_DrawDude
 * The popup's window is on the case's window, and its portrait is PORTRAIT_PICTURE.
 * numbers: whose portrait it is, of the game's figures, the powers and the tribes; where
 *          the box of text starts, across and down, and how wide it is
 * more: how wide the window is */
#define PORTRAIT_PICTURE 0x900

extern void Popup_DrawDude(Popup *popup);
extern int g_popup_dude;
extern int g_popup_nation;
extern int g_popup_tribe;

static void draw_Popup_DrawDude(void)
{
    __builtin_memset(&popup, 0, sizeof popup);
    highlighted_window.win = (void *)drawn.window;
    popup.win = &highlighted_window;
    number_pictures(&popup.portrait, 1, PORTRAIT_PICTURE);
    g_popup_dude = drawn.numbers[0];
    g_popup_nation = drawn.numbers[1];
    g_popup_tribe = drawn.numbers[2];
    popup.box_x = drawn.numbers[3];
    popup.box_y = drawn.numbers[4];
    popup.box_w = drawn.numbers[5];
    popup.win_w = drawn.more[0];
    Popup_DrawDude(&popup);
}
static void run_Popup_DrawDude_cases(void) { run_drawn_cases(draw_Popup_DrawDude); }

/* Popup_fill_area
 * As for Popup_DrawDude; the popup's tile is WINDOW_TILE_PICTURE and the game's background
 * tile BACKGROUND_TILE_PICTURE.
 * more: how wide the window is, how tall the box is, whether the popup is framed, and how
 *       wide and tall its port is */
#define WINDOW_TILE_PICTURE 0x910

extern void Popup_fill_area(Popup *popup, int unused1, int unused2, int unused3, int unused4);
/* The picture popups tile their boxes with. */
__attribute__((weak)) Sprite g_background_tile;

static void draw_Popup_fill_area(void)
{
    __builtin_memset(&popup, 0, sizeof popup);
    __builtin_memset(&highlighted_window, 0, sizeof highlighted_window);
    highlighted_window.win = (void *)drawn.window;
    highlighted_window.w = drawn.more[3];
    highlighted_window.h = drawn.more[4];
    popup.win = &highlighted_window;
    number_pictures(&popup.portrait, 1, PORTRAIT_PICTURE);
    number_pictures((Sprite *)&popup.tile, 1, WINDOW_TILE_PICTURE);
    number_pictures(&g_background_tile, 1, BACKGROUND_TILE_PICTURE);
    g_popup_dude = drawn.numbers[0];
    g_popup_nation = drawn.numbers[1];
    g_popup_tribe = drawn.numbers[2];
    popup.box_x = drawn.numbers[3];
    popup.box_y = drawn.numbers[4];
    popup.box_w = drawn.numbers[5];
    popup.win_w = drawn.more[0];
    popup.box_h = drawn.more[1];
    popup.framed = drawn.more[2];
    Popup_fill_area(&popup, 0, 0, 0, 0);
}
static void run_Popup_fill_area_cases(void) { run_drawn_cases(draw_Popup_fill_area); }

/* popup_done
 * The popup is current, and its window is the window drawn on.
 * numbers: the popup's flags; whether its window's modal loop runs; the modal window
 * answer: the popup's flags and whether the loop runs afterwards; before them, the modal
 *         window afterwards (32-bit) */
extern void popup_done(void);

static void draw_popup_done(void)
{
    EventWin *window = (EventWin *)(drawn_window + PORT_DIALOG_BASE);
    far_ref modal_window;

    __builtin_memset(&popup, 0, sizeof popup);
    popup.flags = drawn.numbers[0];
    popup.win = drawn_window;
    window->running = drawn.numbers[1];
    g_modal_win = (EventWin *)(far_ref)(u16)drawn.numbers[2];
    g_cur_dialog = &popup;
    popup_done();
    modal_window = (far_ref)g_modal_win;
    write_exactly(&modal_window, sizeof modal_window);
    drawn_result = popup.flags;
    second_drawn_result = window->running;
}
static void run_popup_done_cases(void) { run_drawn_cases(draw_popup_done); }

static void draw_RedrawSpriteSquare(void)
{
    set_up_highlighted_popup();
    RedrawSpriteSquare();
}
static void run_RedrawSpriteSquare_cases(void) { run_drawn_cases(draw_RedrawSpriteSquare); }

/* ColonyWin_build_list_add
 * The first CONSTRUCTION_COLONIES colonies, the buildings and the unit types hold patterns;
 * each building is named by the stored text of its number and each unit type by the one
 * FIRST_UNIT_NAME_TEXT past its number. The first stored text starts with
 * SMALL_FIRST_LETTER, so that one name starts with a small letter. The words of building
 * nothing, of a building complete, of nothing, of tools and of hammers are the stored texts
 * 1 to 5. The colony the screen shows is current and has put in the case's hammers.
 * case: a popup script whose steps are not run, then the colony, its hammers and
 *       CONSTRUCTION_ITEMS items to add in turn (16-bit each)
 * answer: the popup as write_scripted_popup writes it */
#define CONSTRUCTION_ITEMS 4
#define CONSTRUCTION_COLONIES 4
#define CONSTRUCTION_BUILDINGS 42
#define CONSTRUCTION_UNIT_TYPES 24
#define FIRST_UNIT_NAME_TEXT 40
#define CONSTRUCTION_BUILDING_SALT 211
#define CONSTRUCTION_UNIT_TYPE_SALT 223
#define CONSTRUCTION_COLONY_SALT 227
#define COLONY_SCREEN_BYTES 2580
#define COLONY_SCREEN_COLONY_OFFSET 2578
#define NO_PRODUCTION_TITLE 5
#define MISC_NOTHING_WORD 32
#define MISC_COMPLETE_WORD 127
#define TOOLS_GOODS 14
#define HAMMERS_GOODS 16
#define SMALL_FIRST_LETTER 'q'

extern void ColonyWin_build_list_add(void *colony_screen, Popup *popup, int item);

struct construction_items {
    i16 colony;
    i16 hammers;
    i16 items[CONSTRUCTION_ITEMS];
};

static char shown_colony_screen[COLONY_SCREEN_BYTES];

static void set_up_construction(const struct construction_items *construction)
{
    int number;

    fill_with_pattern(g_buildings, CONSTRUCTION_BUILDINGS * sizeof(BuildingRec),
                      CONSTRUCTION_BUILDING_SALT);
    for (number = 0; number < CONSTRUCTION_BUILDINGS; number++)
        g_buildings[number].name = number;
    fill_with_pattern(g_unit_types, CONSTRUCTION_UNIT_TYPES * sizeof(UnitType),
                      CONSTRUCTION_UNIT_TYPE_SALT);
    for (number = 0; number < CONSTRUCTION_UNIT_TYPES; number++)
        g_unit_types[number].name = FIRST_UNIT_NAME_TEXT + number;
    ((char *)g_text_pool.ptr)[0] = SMALL_FIRST_LETTER;
    g_ctitle_word[NO_PRODUCTION_TITLE] = 1;
    g_misc_words[MISC_COMPLETE_WORD] = 2;
    g_misc_words[MISC_NOTHING_WORD] = 3;
    g_goods_name_word[TOOLS_GOODS] = 4;
    g_goods_name_word[HAMMERS_GOODS] = 5;
    fill_with_pattern(g_colonies, CONSTRUCTION_COLONIES * sizeof(Colony),
                      CONSTRUCTION_COLONY_SALT);
    g_colonies[construction->colony].hammers = construction->hammers;
    g_cur_colony_idx = construction->colony;
    __builtin_memset(shown_colony_screen, 0, sizeof shown_colony_screen);
    __builtin_memcpy(shown_colony_screen + COLONY_SCREEN_COLONY_OFFSET, &construction->colony,
                     sizeof construction->colony);
}

static void run_ColonyWin_build_list_add_cases(void)
{
    struct popup_script script;
    struct construction_items construction;
    int item;

    store_two_letter_texts();
    while (read_popup_script(&script) && read_exactly(&construction, sizeof construction)) {
        set_up_construction(&construction);
        for (item = 0; item < CONSTRUCTION_ITEMS; item++)
            ColonyWin_build_list_add(shown_colony_screen, &popup, construction.items[item]);
        write_scripted_popup();
        width_of_a_letter = 0;
    }
}

/* The grid is in the case's inside.
 * numbers: where the grid's last picture went, across and down; the picture.
 * answer's numbers: where this picture went, across and down. */
static void draw_PopGuy(void)
{
    g_report_rect = &((ColChild *)drawn_window)->rect;
    g_layout_x = drawn.numbers[0];
    g_layout_y = drawn.numbers[1];
    PopGuy((GRPort *)drawn_window, drawn.numbers[2]);
    drawn_result = (i16)g_layout_x;
    second_drawn_result = (i16)g_layout_y;
}
static void run_PopGuy_cases(void) { run_drawn_cases(draw_PopGuy); }

/* numbers:      the picture; how many are laid out and how many drawn; where the row
 *               starts, across and down; the span.
 * more numbers: the wider span; how many are marked; the style; whether counts are drawn. */
static void draw_DrawIconRow(void)
{
    g_draw_labels = drawn.more[3];
    DrawIconRow((GRPort *)drawn_window, drawn.numbers[0], drawn.numbers[1], drawn.numbers[2],
                drawn.numbers[3], drawn.numbers[4], drawn.numbers[5], drawn.more[0],
                drawn.more[1], drawn.more[2]);
}
static void run_DrawIconRow_cases(void) { run_drawn_cases(draw_DrawIconRow); }

#define MOST_STACKS 3

/* numbers:      where the row starts, across and down; the room for it; the gap between
 *               its stacks; whether counts are drawn.
 * more numbers: how many stacks the row has, then the kind, the count and the marked
 *               count of each of MOST_STACKS. */
static void draw_DrawMultiIconRow(void)
{
    int stack;

    g_draw_labels = drawn.numbers[4];
    g_row_count = drawn.more[0];
    for (stack = 0; stack < MOST_STACKS; stack++) {
        g_row.kind[stack] = drawn.more[1 + 3 * stack];
        g_row.count[stack] = drawn.more[2 + 3 * stack];
        g_row.part[stack] = drawn.more[3 + 3 * stack];
    }
    DrawMultiIconRow((GRPort *)drawn_window, drawn.numbers[0], drawn.numbers[1],
                     drawn.numbers[2], drawn.numbers[3]);
}
static void run_DrawMultiIconRow_cases(void) { run_drawn_cases(draw_DrawMultiIconRow); }

#define GOODS_KINDS 16

/* Where the Europe screen keeps the port of its picture is found by having it show a part
 * of the picture once; the power it shows follows what all the game's windows begin with.
 * numbers: the power whose Europe the screen shows; whether the strip is shown at once.
 * more: the price of the first kind of goods and how much dearer each next kind is; the
 *       spread of the first kind, each next kind's being one more; the goods boycotted. */
static void draw_EuropeWin_DrawMarket(void)
{
    i16 *shown_nation = (i16 *)(drawn_window + PORT_SIZEOF_COLCHILD);
    Nation *nation = &g_nations[drawn.numbers[0]];
    int goods;

    EuropeWin_UpdateEurope((void *)drawn_window, 0, 0, 0, 0);
    last_copied_from->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    *shown_nation = drawn.numbers[0];
    for (goods = 0; goods < GOODS_KINDS; goods++) {
        nation->price[goods] = (signed char)(drawn.more[0] + goods * drawn.more[1]);
        g_goods[goods].spread = (signed char)(drawn.more[2] + goods);
    }
    nation->boycott = drawn.more[3];
    EuropeWin_DrawMarket((void *)drawn_window, drawn.numbers[1]);
}
static void run_EuropeWin_DrawMarket_cases(void) { run_drawn_cases(draw_EuropeWin_DrawMarket); }

__attribute__((weak)) GRPort g_map_port;

/* numbers: the area asked for: across, down, width and height. */
static void draw_MapWin_UpdateTerrain(void)
{
    g_map_port.win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    MapWin_UpdateTerrain((MapWin *)drawn_window, drawn.numbers[0], drawn.numbers[1],
                         drawn.numbers[2], drawn.numbers[3]);
}
static void run_MapWin_UpdateTerrain_cases(void) { run_drawn_cases(draw_MapWin_UpdateTerrain); }

static void draw_MapWin_UpdateTerrain_all(void)
{
    g_map_port.win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    MapWin_UpdateTerrain_all((MapWin *)drawn_window);
}
static void run_MapWin_UpdateTerrain_all_cases(void)
{
    run_drawn_cases(draw_MapWin_UpdateTerrain_all);
}

extern void UpdateTerrain(void);

/* The game's map window is the case's window. */
static void draw_UpdateTerrain(void)
{
    g_map_port.win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    __builtin_memcpy(&g_map_window, drawn_window, sizeof g_map_window);
    UpdateTerrain();
}
static void run_UpdateTerrain_cases(void) { run_drawn_cases(draw_UpdateTerrain); }

/* numbers: the square's column and row; the first column and row the map shows; how far
 *          the map is zoomed. */
static void draw_MapWin_DrawCursor(void)
{
    g_view_x0 = drawn.numbers[2];
    g_view_y0 = drawn.numbers[3];
    ((MapWin *)drawn_window)->zoom = drawn.numbers[4];
    MapWin_DrawCursor((MapWin *)drawn_window, drawn.numbers[0], drawn.numbers[1]);
}
static void run_MapWin_DrawCursor_cases(void) { run_drawn_cases(draw_MapWin_DrawCursor); }

/* map_draw_tile_rect
 * The map's drawing port is on the case's surface with PICTURE_SURFACE_MARK turned over;
 * its pixels and rows, and the window's, are the TILE_WIPE_ values.
 * numbers: the first square's column and row, how many columns and rows, and the first
 *          column and row shown
 * more: how far the map is zoomed, then the game's random numbers, low word first
 * answer: the game's random numbers after (32-bit), before the drawn answer */
#define TILE_WIPE_MAP_PIXELS ((void *)0x10703100)
#define TILE_WIPE_MAP_ROWS ((void *)0x10703200)
#define TILE_WIPE_WINDOW_PIXELS ((void *)0x10703300)
#define TILE_WIPE_WINDOW_ROWS ((void *)0x10703400)

extern void map_draw_tile_rect(MapWin *window, int column, int row, int columns, int rows);

static void draw_map_draw_tile_rect(void)
{
    GRPort *window_port = (GRPort *)drawn_window;

    __builtin_memset(&g_map_port, 0, sizeof g_map_port);
    g_map_port.win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    g_map_port.bits = TILE_WIPE_MAP_PIXELS;
    g_map_port.rows = TILE_WIPE_MAP_ROWS;
    window_port->bits = TILE_WIPE_WINDOW_PIXELS;
    window_port->rows = TILE_WIPE_WINDOW_ROWS;
    g_view_x0 = drawn.numbers[4];
    g_view_y0 = drawn.numbers[5];
    ((MapWin *)drawn_window)->zoom = drawn.more[0];
    generator_state = (u32)(unsigned short)drawn.more[1] | (u32)(unsigned short)drawn.more[2] << 16;
    map_draw_tile_rect((MapWin *)drawn_window, drawn.numbers[0], drawn.numbers[1],
                       drawn.numbers[2], drawn.numbers[3]);
    write_generator_state();
}
static void run_map_draw_tile_rect_cases(void) { run_drawn_cases(draw_map_draw_tile_rect); }

/* draw_marker
 * numbers: the icon, the place across and down from the frame's corner, the marks of what
 *          is drawn, and how far the map is zoomed */
extern void draw_marker(MapWin *window, int picture, int x, int y, int marks);

static void draw_draw_marker(void)
{
    ((MapWin *)drawn_window)->zoom = drawn.numbers[4];
    draw_marker((MapWin *)drawn_window, drawn.numbers[0], drawn.numbers[1], drawn.numbers[2],
                drawn.numbers[3]);
}
static void run_draw_marker_cases(void) { run_drawn_cases(draw_draw_marker); }

/* map_draw_marker, given the cases of draw_marker; the game's map window, cleared, has the
 * port and the frame of the case's window. */
extern void map_draw_marker(int picture, int x, int y, int marks);

static void draw_map_draw_marker(void)
{
    __builtin_memset(&g_map_window, 0, sizeof g_map_window);
    ((GRPort *)&g_map_window)->win = (void *)drawn.surface;
    ((GRPort *)&g_map_window)->w = drawn.port_width;
    ((ColChild *)&g_map_window)->rect = ((ColChild *)drawn_window)->rect;
    g_map_window.zoom = drawn.numbers[4];
    map_draw_marker(drawn.numbers[0], drawn.numbers[1], drawn.numbers[2], drawn.numbers[3]);
}
static void run_map_draw_marker_cases(void) { run_drawn_cases(draw_map_draw_marker); }

/* The system sets a dot of a drawing port: noted with the port's surface, the dot's place
 * across and down and the colour as the three numbers. */
__attribute__((weak)) void SetPixel(void *port, int x, int y, int color)
{
    struct noted_call *note = note_call(SET_PIXEL, ((GRPort *)port)->win);

    note->numbers[0] = x;
    note->numbers[1] = y;
    note->numbers[2] = color;
}

/* draw_palette_chart
 * The calls are noted a stretch at a time, and the port's bounds are the screen's.
 * more: the first call noted, low word first */
extern void draw_palette_chart(void *port);

static void draw_draw_palette_chart(void)
{
    noting_a_stretch = 1;
    first_call_noted = (int)((u32)(unsigned short)drawn.more[0] | (u32)(unsigned short)drawn.more[1] << 16);
    calls_passed_over = 0;
    SetRect(&((GRPort *)drawn_window)->bounds, 0, 0, 640, 480);
    draw_palette_chart(drawn_window);
    noting_a_stretch = 0;
}
static void run_draw_palette_chart_cases(void) { run_drawn_cases(draw_draw_palette_chart); }

/* MapWin_PieceIconDraw
 * The picture drawn is PIECE_PICTURE.
 * numbers: where the picture is drawn in the window's frame, across and down; the parts
 *          drawn; how far the map is zoomed */
#define PIECE_PICTURE 0x930

extern void MapWin_PieceIconDraw(MapWin *window, Sprite *sprite, int x, int y, int flags);

static void draw_MapWin_PieceIconDraw(void)
{
    Sprite piece;

    number_pictures(&piece, 1, PIECE_PICTURE);
    ((MapWin *)drawn_window)->zoom = drawn.numbers[3];
    MapWin_PieceIconDraw((MapWin *)drawn_window, &piece, drawn.numbers[0], drawn.numbers[1],
                         drawn.numbers[2]);
}
static void run_MapWin_PieceIconDraw_cases(void) { run_drawn_cases(draw_MapWin_PieceIconDraw); }

/* map_draw_unit_marks
 * The game's map window is the case's window. The picture drawn is PIECE_PICTURE.
 * numbers: as for MapWin_PieceIconDraw */
extern void map_draw_unit_marks(void *sprite, int x, int y, int flags);

static void draw_map_draw_unit_marks(void)
{
    Sprite piece;

    number_pictures(&piece, 1, PIECE_PICTURE);
    __builtin_memcpy(&g_map_window, drawn_window, sizeof g_map_window);
    g_map_window.zoom = drawn.numbers[3];
    map_draw_unit_marks(&piece, drawn.numbers[0], drawn.numbers[1], drawn.numbers[2]);
}
static void run_map_draw_unit_marks_cases(void) { run_drawn_cases(draw_map_draw_unit_marks); }

/* InfoCargo
 * Each nation values each kind of goods at the kind's number times the case's step, plus
 * the nation's number. The pictures of loads are made wider than they are numbered by the
 * same amount.
 * numbers: the unit; where the row is drawn, across and down; the unit's byte of owner
 *          and flags; how much wider the pictures of loads are; the step of the values
 * more: how many cargo slots the unit uses; its three bytes of goods, two to a number,
 *       the first in the low byte; its six amounts, likewise */
#define VALUED_NATIONS 4
#define VALUED_GOODS 16
#define FIRST_LOAD_PICTURE 0x17
#define LOAD_PICTURES 0x20

extern void InfoCargo(GRPort *port, int u, int x, int y);
__attribute__((weak)) unsigned char g_goods_value[VALUED_NATIONS][VALUED_GOODS];

static void draw_InfoCargo(void)
{
    Unit *unit = &g_units[drawn.numbers[0]];
    int byte;
    int nation;
    int goods;
    int picture;

    __builtin_memset(unit, 0, sizeof *unit);
    unit->flags = (unsigned char)drawn.numbers[3];
    unit->cargo_count = (unsigned char)drawn.more[0];
    for (byte = 0; byte < 3; byte++)
        unit->cargo[byte] = (unsigned char)(drawn.more[1 + byte / 2] >> (8 * (byte % 2)));
    for (byte = 0; byte < 6; byte++)
        unit->hold.amount[byte] = (unsigned char)(drawn.more[3 + byte / 2] >> (8 * (byte % 2)));
    for (nation = 0; nation < VALUED_NATIONS; nation++)
        for (goods = 0; goods < VALUED_GOODS; goods++)
            g_goods_value[nation][goods] = (unsigned char)(goods * drawn.numbers[5] + nation);
    for (picture = FIRST_LOAD_PICTURE; picture < FIRST_LOAD_PICTURE + LOAD_PICTURES; picture++)
        g_icon_sprites[picture].area.right += drawn.numbers[4];
    InfoCargo((GRPort *)drawn_window, drawn.numbers[0], drawn.numbers[1], drawn.numbers[2]);
}
static void run_InfoCargo_cases(void) { run_drawn_cases(draw_InfoCargo); }

#define GOODS_NAMES 20
#define SPECIALTIES 28

/* Each kind of goods is named by the stored text of its number, and each speciality's
 * expert by the stored text of its number and twenty more.
 * numbers: the goods; the speciality; how far down the line is; the stored texts that say
 *          "fish" and "with". */
static void draw_PediaWin_CargoLine(void)
{
    int number;

    for (number = 0; number < GOODS_NAMES; number++)
        g_goods_name_word[number] = (i16)number;
    for (number = 0; number < SPECIALTIES; number++)
        g_spec_recs[number].expert = (i16)(GOODS_NAMES + number);
    g_misc_words[MISC_FISH] = drawn.numbers[3];
    g_misc_words[MISC_WITH] = drawn.numbers[4];
    PediaWin_CargoLine((PediaWin *)drawn_window, drawn.numbers[0], drawn.numbers[1],
                       drawn.numbers[2]);
}
static void run_PediaWin_CargoLine_cases(void) { run_drawn_cases(draw_PediaWin_CargoLine); }

/* PediaWin_DoCargoArticle
 * Goods and experts are named as for PediaWin_CargoLine; the line about fish names stored
 * text 60 and 61. Entry k is goods numbers[2] + k. The encyclopedia's words and the goods'
 * articles of CARGO_TEXTS are served by name.
 * numbers: how many entries are listed, the place of the one chosen (-1 for none), the
 *          first entry's goods. */
#define CARGO_TEXTS                                                                            \
    "PEDIA\0Cargo\nUnits\nTerrain\nJobs\nBuildings\nFounding Father\nConcepts\n\0"             \
    "CARGO0\0Food feeds\0"                                                                     \
    "CARGO2\0Tobacco^grows\0"                                                                  \
    "CARGO6\0{Ore} is dug\0"                                                                   \
    "CARGO7\0Silver\0"                                                                         \
    "CARGO8\0Horses breed\0"                                                                   \
    "CARGO11\0\0"                                                                              \
    "CARGO13\0Trade goods come from Europe\0"                                                  \
    "CARGO14\0Tools\0"                                                                         \
    "CARGO19\0Past the goods\0"                                                                \
    "\0"
#define CARGO_GROUP 0
extern void PediaWin_DoCargoArticle(PediaWin *o);

static void draw_PediaWin_DoCargoArticle(void)
{
    PediaWin *window = (PediaWin *)drawn_window;
    VList *list = (VList *)window->list;
    int number;

    for (number = 0; number < GOODS_NAMES; number++)
        g_goods_name_word[number] = (i16)number;
    for (number = 0; number < SPECIALTIES; number++)
        g_spec_recs[number].expert = (i16)(GOODS_NAMES + number);
    g_misc_words[MISC_FISH] = 60;
    g_misc_words[MISC_WITH] = 61;
    construct_index_list(list);
    for (number = 0; number < drawn.numbers[0]; number++)
        PediaWin_AddString(window, 0, CARGO_GROUP, drawn.numbers[2] + number);
    window->sel = drawn.numbers[1];
    serve_named_texts(CARGO_TEXTS);
    PediaWin_DoCargoArticle(window);
    serve_named_texts(0);
    g_wrap_font = 0;
    PediaWin_EmptyStringList(window);
    destroy_index_list(list);
}
static void run_PediaWin_DoCargoArticle_cases(void)
{
    run_drawn_cases(draw_PediaWin_DoCargoArticle);
}


#define BUILDINGS_WITH_THE_CUSTOM_HOUSE 2

/* Where the colony screen keeps the port of its picture is found by having it show a part
 * of the picture once, and where it keeps its colony's number by having it close once.
 * The colony the screen names and the one that becomes current, where they differ, are
 * given what the other is not: the named one the amounts and the buildings, the current
 * one the warehouse and what its custom house sells.
 * numbers: the colony the screen shows; whether the strip is shown at once.
 * more: how many colonies there are; how much of the first kind of goods the colony holds
 *       and how much more of each next kind; the level of its warehouse; the goods its
 *       custom house sells; the byte of its buildings that holds the custom house.
 * answer's numbers: the colony the game was last asked for, and the record that is current. */
/* Where the colony screen keeps its colony's number: the first byte its closing changes. */
static int colony_number_place(void)
{
    static char window_before[SCREEN_OBJECT_BYTES];
    int number_place = 0;

    __builtin_memcpy(window_before, drawn_window, sizeof drawn_window);
    ColonyWin_Done((void *)drawn_window);
    while (number_place < SCREEN_OBJECT_BYTES - 2
           && drawn_window[number_place] == window_before[number_place])
        number_place++;
    __builtin_memcpy(drawn_window, window_before, sizeof drawn_window);
    return number_place;
}

static void draw_ColonyWin_DrawMarket(void)
{
    Colony *shown = &g_colonies[drawn.numbers[0]];
    Colony *current =
        drawn.numbers[0] >= 0 && drawn.numbers[0] < drawn.more[0] ? shown : &g_colonies[0];
    int number_place = colony_number_place();
    int goods;

    ColonyWin_UpdateColony((void *)drawn_window, 0, 0, 0, 0);
    last_copied_from->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    *(i16 *)(drawn_window + number_place) = drawn.numbers[0];

    g_game.colony_count = drawn.more[0];
    __builtin_memset(&g_colonies[0], 0, sizeof g_colonies[0]);
    __builtin_memset(shown, 0, sizeof *shown);
    if (current != shown) {
        current->flags[BUILDINGS_WITH_THE_CUSTOM_HOUSE] = (signed char)~drawn.more[5];
        shown->warehouses = (unsigned char)(drawn.more[3] + 1);
        *(i16 *)shown->flags2 = (i16)~drawn.more[4];
    }
    for (goods = 0; goods < GOODS_KINDS; goods++)
        shown->stock[goods] = (i16)(drawn.more[1] + goods * drawn.more[2]);
    shown->flags[BUILDINGS_WITH_THE_CUSTOM_HOUSE] = (signed char)drawn.more[5];
    current->warehouses = (unsigned char)drawn.more[3];
    *(i16 *)current->flags2 = drawn.more[4];
    ColonyWin_DrawMarket((void *)drawn_window, drawn.numbers[1]);
    drawn_result = (i16)g_cur_colony_idx;
    second_drawn_result = (i16)(g_cur_colony_rec - g_colonies);
}
static void run_ColonyWin_DrawMarket_cases(void) { run_drawn_cases(draw_ColonyWin_DrawMarket); }

/* ColonyWin_DrawIndividual
 * The colony screen names its colony as for ColonyWin_DrawMarket. The slots' spans are the
 * program's own, and the chosen colonist's box is drawn in SELECTION_TEXT_COLOUR.
 * numbers: the colony; the job; where the row starts, across and down; the slot; the
 *          colonist chosen
 * more: how many colonies there are; the colony's population; the jobs of its first
 *       PEOPLE_DRAWN people, two to a number, the first in the low byte; then their
 *       specialities in the same way */
#define PEOPLE_DRAWN 8
#define SLOT_KINDS 5
#define SELECTION_TEXT_COLOUR 0x4b

extern void ColonyWin_DrawIndividual(void *window, int job, int x, int y, int slot);

static const int program_slot_spans[SLOT_KINDS] = { 0x20, 0x2a, 0x32, 0x82, 0 };

static unsigned char byte_of_pair(int first_pair, int person)
{
    return (unsigned char)(drawn.more[first_pair + person / 2] >> (8 * (person % 2)));
}

static void draw_ColonyWin_DrawIndividual(void)
{
    Colony *colony = &g_colonies[drawn.numbers[0]];
    int number_place = colony_number_place();
    int person;

    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    *(i16 *)(drawn_window + number_place) = drawn.numbers[0];
    g_game.colony_count = drawn.more[0];
    __builtin_memset(&g_colonies[0], 0, sizeof g_colonies[0]);
    __builtin_memset(colony, 0, sizeof *colony);
    colony->pop = (signed char)drawn.more[1];
    for (person = 0; person < PEOPLE_DRAWN; person++) {
        colony->jobs[person] = byte_of_pair(2, person);
        colony->spec[person] = byte_of_pair(2 + PEOPLE_DRAWN / 2, person);
    }
    __builtin_memcpy(g_slot_span, program_slot_spans, sizeof program_slot_spans);
    g_selected_colonist = drawn.numbers[5];
    g_text_colour = SELECTION_TEXT_COLOUR;
    ColonyWin_DrawIndividual((void *)drawn_window, drawn.numbers[1], drawn.numbers[2],
                             drawn.numbers[3], drawn.numbers[4]);
}
static void run_ColonyWin_DrawIndividual_cases(void)
{
    run_drawn_cases(draw_ColonyWin_DrawIndividual);
}

/* ColonyWin_DrawATree
 * The colony screen names its colony as for ColonyWin_DrawMarket. The table of each kind of
 * site's ground is the program's own.
 * numbers: the colony; where the ground is drawn, across and down; the kind of site; how
 *          many colonies there are
 * answer's numbers: the colony the game was last asked for, and the record that is current. */
#define SITE_KINDS 5

static const int16_t program_site_grounds[SITE_KINDS] = { 0x2d, 0x2c, 0x2b, 0, 0x2e };

static void draw_ColonyWin_DrawATree(void)
{
    int number_place = colony_number_place();

    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    *(i16 *)(drawn_window + number_place) = drawn.numbers[0];
    g_game.colony_count = drawn.numbers[4];
    __builtin_memcpy(g_site_ground, program_site_grounds, sizeof program_site_grounds);
    ColonyWin_DrawATree((void *)drawn_window, drawn.numbers[1], drawn.numbers[2],
                        drawn.numbers[3]);
    drawn_result = (i16)g_cur_colony_idx;
    second_drawn_result = (i16)(g_cur_colony_rec - g_colonies);
}
static void run_ColonyWin_DrawATree_cases(void) { run_drawn_cases(draw_ColonyWin_DrawATree); }

/* ColonyWin_DrawProduction
 * The colony screen names its colony as for ColonyWin_DrawMarket. The record of the item
 * the colony builds is given its cost and its name; the hammer's picture is given the
 * case's size.
 * numbers: the colony; the item it builds; the hammers put in; the tools it holds; the
 *          width and height of the hammer's picture
 * more: how many colonies there are; the item's hammers (for a unit, its byte of them);
 *       its tools in tens; the text that names it; the highlight colour; the texts of the
 *       word for requiring and of the tools
 * answer's numbers: the colony the game was last asked for, and the record that is current. */
#define HAMMERS_PICTURE 0x37
#define BUILDING_KINDS 42
#define BUILDABLE_UNIT_KINDS 7
#define FIRST_BUILDABLE_UNIT_KIND 11

extern void ColonyWin_DrawProduction(void *window);

static void give_the_item_its_record(int item)
{
    int unit_kind = item - BUILDING_KINDS + FIRST_BUILDABLE_UNIT_KIND;

    if (item >= 0 && item < BUILDING_KINDS) {
        g_buildings[item].name = drawn.more[3];
        g_buildings[item].tools = (signed char)drawn.more[2];
        g_buildings[item].hammers = drawn.more[1];
    } else if (item >= BUILDING_KINDS && item < BUILDING_KINDS + BUILDABLE_UNIT_KINDS) {
        g_unit_types[unit_kind].name = drawn.more[3];
        g_unit_types[unit_kind].tools = (unsigned char)drawn.more[2];
        g_unit_types[unit_kind].hammers = (unsigned char)drawn.more[1];
    } else
        g_misc_words[MISC_NOTHING] = drawn.more[3];
}

static void draw_ColonyWin_DrawProduction(void)
{
    Colony *colony = &g_colonies[drawn.numbers[0]];
    int number_place = colony_number_place();

    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    *(i16 *)(drawn_window + number_place) = drawn.numbers[0];
    g_game.colony_count = drawn.more[0];
    __builtin_memset(&g_colonies[0], 0, sizeof g_colonies[0]);
    __builtin_memset(colony, 0, sizeof *colony);
    colony->item = (signed char)drawn.numbers[1];
    colony->hammers = drawn.numbers[2];
    colony->stock[TOOLS_GOODS] = drawn.numbers[3];
    g_icon_sprites[HAMMERS_PICTURE].area.right = drawn.numbers[4];
    g_icon_sprites[HAMMERS_PICTURE].area.bottom = drawn.numbers[5];
    give_the_item_its_record(colony->item);
    g_text_colour = (unsigned char)drawn.more[4];
    g_misc_words[MISC_REQUIRES] = drawn.more[5];
    g_goods_name_word[TOOLS_GOODS] = drawn.more[6];
    ColonyWin_DrawProduction((void *)drawn_window);
    drawn_result = (i16)g_cur_colony_idx;
    second_drawn_result = (i16)(g_cur_colony_rec - g_colonies);
}
static void run_ColonyWin_DrawProduction_cases(void)
{
    run_drawn_cases(draw_ColonyWin_DrawProduction);
}

/* ColonyWin_DrawColonists
 * The colony screen names its colony as for ColonyWin_DrawMarket, and shows its picture
 * as there. Its panel number lies PANEL_BEFORE_COLONY bytes before the colony's number.
 * The colony's people inside have specialities in steps from the first, modulo
 * SPECIALITY_KINDS, and every third the case's job; the colonists on its square are the
 * first units, each above the next, of a unit kind whose job is nought, with the
 * specialities that follow. The colony needs BELLS_FOR_ALL bells for all to back
 * independence.
 * numbers: the colony; whether the panel is copied to the window, and in the high byte
 *          whether a scout visits; the colonist picked on the screen; the one picked in
 *          the panel's row, and in the high byte the highlight colour; the panel's mode,
 *          and in the high byte its toggle; the screen's panel, and in the high byte
 *          whether the counts of icons are shown
 * more: how many colonies there are, and the difficulty; the people inside, and the
 *       colonists on the square; the first speciality and the step; the job of every
 *       third person and the colony's owner; the control of every European nation and
 *       the fish caught; the colony's bells; the food made, eaten and short of; the
 *       crosses, and the bells made
 * answer's numbers: the gap between portraits, and in the high byte whether icons are
 * labelled afterwards; the record that is current. */
#define PANEL_BEFORE_COLONY 8
#define SPECIALITY_KINDS 29
#define BELLS_FOR_ALL 100
#define SQUARE_UNIT_KIND 1
#define EUROPEAN_NATIONS 4
#define FOOD 0
#define CROSSES 17
#define BELLS_MADE 18
#define TALLIES 20

extern void ColonyWin_DrawColonists(void *window, int redraw);
__attribute__((weak)) int g_tile_colonists;
__attribute__((weak)) int g_row_colonist;
__attribute__((weak)) int g_scout_visit;
__attribute__((weak)) signed char g_portrait_gap;
__attribute__((weak)) unsigned char g_fish_food;
__attribute__((weak)) int g_panel_mode;
__attribute__((weak)) int g_panel_toggle;
__attribute__((weak)) int g_tile_first_unit;

static int low_byte(int number) { return (signed char)number; }
static int high_byte(int number) { return (signed char)(number >> 8); }

static int speciality_of(int person)
{
    return ((unsigned char)drawn.more[2] + person * high_byte(drawn.more[2])) % SPECIALITY_KINDS;
}

static void put_people_into(Colony *colony)
{
    int inside = low_byte(drawn.more[1]);
    int on_square = high_byte(drawn.more[1]);
    int person;
    int unit;

    colony->pop = (signed char)inside;
    for (person = 0; person < inside; person++) {
        colony->jobs[person] = person % 3 == 2 ? (unsigned char)drawn.more[3] : 0;
        colony->spec[person] = (unsigned char)speciality_of(person);
    }
    g_tile_colonists = on_square;
    g_tile_first_unit = on_square > 0 ? 0 : -1;
    g_unit_type_class[SQUARE_UNIT_KIND] = 0;
    for (unit = 0; unit < on_square; unit++) {
        __builtin_memset(&g_units[unit], 0, sizeof g_units[unit]);
        g_units[unit].type = SQUARE_UNIT_KIND;
        g_units[unit].spec = (char)speciality_of(inside + unit);
        g_units[unit].link2 = unit + 1 < on_square ? unit + 1 : -1;
    }
}

static void draw_ColonyWin_DrawColonists(void)
{
    Colony *colony = &g_colonies[drawn.numbers[0]];
    int number_place = colony_number_place();
    int nation;
    int tally;

    ColonyWin_UpdateColony((void *)drawn_window, 0, 0, 0, 0);
    last_copied_from->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    *(i16 *)(drawn_window + number_place) = drawn.numbers[0];
    *(i16 *)(drawn_window + number_place - PANEL_BEFORE_COLONY) = low_byte(drawn.numbers[5]);
    g_show_icon_counts = (unsigned char)high_byte(drawn.numbers[5]);

    g_game.colony_count = (unsigned char)drawn.more[0];
    g_game.difficulty = (unsigned char)high_byte(drawn.more[0]);
    __builtin_memset(&g_colonies[0], 0, sizeof g_colonies[0]);
    __builtin_memset(colony, 0, sizeof *colony);
    put_people_into(colony);
    colony->nation = (unsigned char)high_byte(drawn.more[3]);
    colony->bells = drawn.more[5];
    colony->bells_cap = BELLS_FOR_ALL;
    for (nation = 0; nation < EUROPEAN_NATIONS; nation++)
        g_nation_text[nation].control = (signed char)low_byte(drawn.more[4]);
    g_fish_food = (unsigned char)high_byte(drawn.more[4]);
    for (tally = 0; tally < TALLIES; tally++) {
        g_prod[tally] = 0;
        g_consumption[tally] = 0;
        g_deficit[tally] = 0;
    }
    g_prod[FOOD] = drawn.more[6];
    g_consumption[FOOD] = drawn.more[7];
    g_deficit[FOOD] = drawn.more[8];
    g_prod[CROSSES] = (unsigned char)drawn.more[9];
    g_prod[BELLS_MADE] = (unsigned char)high_byte(drawn.more[9]);

    g_scout_visit = high_byte(drawn.numbers[1]);
    g_selected_colonist = drawn.numbers[2];
    g_row_colonist = low_byte(drawn.numbers[3]);
    g_text_colour = (unsigned char)high_byte(drawn.numbers[3]);
    g_panel_mode = low_byte(drawn.numbers[4]);
    g_panel_toggle = high_byte(drawn.numbers[4]);
    g_portrait_gap = 0;
    ColonyWin_DrawColonists((void *)drawn_window, low_byte(drawn.numbers[1]));
    drawn_result = (i16)((unsigned char)g_portrait_gap | g_draw_labels << 8);
    second_drawn_result = (i16)(g_cur_colony_rec - g_colonies);
}
static void run_ColonyWin_DrawColonists_cases(void)
{
    run_drawn_cases(draw_ColonyWin_DrawColonists);
}

/* ColonyWin_DrawFort
 * The colony screen names its colony as for ColonyWin_DrawColonists, and the colony's people
 * are put in as there. The units on its square stand in one stack from unit 0 down, on the
 * colony's square, which is off the map. The slots' spans are the program's own.
 * numbers: the colony; where the row starts, across and down; how many the row is laid out
 *          for; the colonist chosen; how many colonists the square is counted to hold
 * more: how many colonies there are; the people inside and on the square, their
 *       specialities and the job of every third person, as for ColonyWin_DrawColonists;
 *       which units on the square are ships, a bit each from the lowest; the colony's
 *       square, across and down; how many units there are
 * answer: the colony made current, by number and by record */
#define SQUARE_SHIP_KIND 13
#define NOT_A_COLONIST (-1)

extern void ColonyWin_DrawFort(void *window, int x, int y, int count);

static void draw_ColonyWin_DrawFort(void)
{
    Colony *colony = &g_colonies[drawn.numbers[0]];
    int number_place = colony_number_place();
    int on_square = high_byte(drawn.more[1]);
    int unit;

    ColonyWin_UpdateColony((void *)drawn_window, 0, 0, 0, 0);
    last_copied_from->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    *(i16 *)(drawn_window + number_place) = drawn.numbers[0];

    g_game.colony_count = drawn.more[0];
    __builtin_memset(&g_colonies[0], 0, sizeof g_colonies[0]);
    __builtin_memset(colony, 0, sizeof *colony);
    put_people_into(colony);
    colony->x = (unsigned char)drawn.more[5];
    colony->y = (unsigned char)(drawn.more[5] >> 8);
    g_unit_type_class[SQUARE_SHIP_KIND] = NOT_A_COLONIST;
    for (unit = 0; unit < on_square; unit++) {
        g_units[unit].link = unit - 1;
        g_units[unit].x = colony->x;
        g_units[unit].y = colony->y;
        if (drawn.more[4] >> unit & 1)
            g_units[unit].type = SQUARE_SHIP_KIND;
    }
    g_game.unit_count = drawn.more[6];
    g_map_size.w = 0;
    g_map_size.h = 0;
    __builtin_memcpy(g_slot_span, program_slot_spans, sizeof program_slot_spans);
    g_tile_colonists = drawn.numbers[5];
    g_selected_colonist = drawn.numbers[4];
    g_text_colour = SELECTION_TEXT_COLOUR;
    ColonyWin_DrawFort((void *)drawn_window, drawn.numbers[1], drawn.numbers[2], drawn.numbers[3]);
    drawn_result = (i16)g_cur_colony_idx;
    second_drawn_result = (i16)(g_cur_colony_rec - g_colonies);
}
static void run_ColonyWin_DrawFort_cases(void) { run_drawn_cases(draw_ColonyWin_DrawFort); }

/* ColonyWin_DrawABuilding
 * The colony screen names its colony as for ColonyWin_DrawColonists, and the colony's people
 * and the units on its square are put in as for ColonyWin_DrawFort. The slots' spans are the
 * program's own. Every building has no lesser level and no job but the one drawn.
 * numbers: the colony; the building; where the site is, across and down; the kind of site;
 *          the colonist chosen
 * more: as for ColonyWin_DrawFort
 * then, 16-bit each: the building being brought in; whether the game draws counts over rows;
 * the bells the printing press and newspaper add; what is made of the first kind of goods,
 * each next kind making one more; the warehouse's level and the capitol's (a byte each); the
 * colony's bits of buildings, the first sixteen and the next; the building's job and its
 * lesser level; how many colonists the square is counted to hold; and for each kind of site
 * its width and height, where its row of workers starts, across and down, and where its row
 * of what is made starts, across and down, and how wide that row is.
 * answer's numbers: the colony the game was last asked for, and the record that is current;
 * then whether counts are drawn over rows afterwards. */
#define SITE_LAYOUT_NUMBERS 7

struct building_site_case {
    i16 new_building;
    i16 show_icon_counts;
    i16 bells_extra;
    i16 first_production;
    i16 levels;
    i16 building_bits[2];
    i16 job;
    i16 lesser_building;
    i16 square_colonists;
    i16 layouts[SITE_KINDS][SITE_LAYOUT_NUMBERS];
} __attribute__((packed));

extern void ColonyWin_DrawABuilding(void *window, int building, int x, int y, int kind);

static void put_the_site_layouts(const struct building_site_case *site)
{
    int kind;

    for (kind = 0; kind < SITE_KINDS; kind++) {
        g_kind_w[kind] = site->layouts[kind][0];
        g_kind_h[kind] = site->layouts[kind][1];
        g_kind_row_x[kind] = site->layouts[kind][2];
        g_kind_row_y[kind] = site->layouts[kind][3];
        g_kind_out_x[kind] = site->layouts[kind][4];
        g_kind_out_y[kind] = site->layouts[kind][5];
        g_kind_out_w[kind] = site->layouts[kind][6];
    }
}

static void put_a_building_site(const struct building_site_case *given)
{
    struct building_site_case site = *given;
    Colony *colony = &g_colonies[drawn.numbers[0]];
    int number_place = colony_number_place();
    int building = drawn.numbers[1];
    int on_square = high_byte(drawn.more[1]);
    int index;

    ColonyWin_UpdateColony((void *)drawn_window, 0, 0, 0, 0);
    last_copied_from->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    *(i16 *)(drawn_window + number_place) = drawn.numbers[0];

    g_game.colony_count = drawn.more[0];
    __builtin_memset(&g_colonies[0], 0, sizeof g_colonies[0]);
    __builtin_memset(colony, 0, sizeof *colony);
    put_people_into(colony);
    colony->x = (unsigned char)drawn.more[5];
    colony->y = (unsigned char)(drawn.more[5] >> 8);
    colony->warehouses = (unsigned char)low_byte(site.levels);
    colony->capitols = (unsigned char)high_byte(site.levels);
    __builtin_memcpy(colony->flags, site.building_bits, sizeof site.building_bits);
    g_unit_type_class[SQUARE_SHIP_KIND] = NOT_A_COLONIST;
    for (index = 0; index < on_square; index++) {
        g_units[index].link = index - 1;
        g_units[index].x = colony->x;
        g_units[index].y = colony->y;
        if (drawn.more[4] >> index & 1)
            g_units[index].type = SQUARE_SHIP_KIND;
    }
    g_game.unit_count = drawn.more[6];
    g_map_size.w = 0;
    g_map_size.h = 0;
    __builtin_memcpy(g_slot_span, program_slot_spans, sizeof program_slot_spans);
    g_tile_colonists = site.square_colonists;
    g_selected_colonist = drawn.numbers[5];
    g_text_colour = SELECTION_TEXT_COLOUR;

    for (index = 0; index < CONSTRUCTION_BUILDINGS; index++) {
        g_buildings[index].prev_level = -1;
        g_job_of_building[index] = -1;
    }
    g_buildings[building].prev_level = (signed char)site.lesser_building;
    g_job_of_building[building] = (signed char)site.job;
    for (index = 0; index < TALLIES; index++)
        g_prod[index] = site.first_production + index;
    g_bells_extra = (unsigned char)site.bells_extra;
    g_new_building = site.new_building;
    g_show_icon_counts = (unsigned char)site.show_icon_counts;
    g_draw_labels = 0;
    put_the_site_layouts(&site);
}

static void draw_ColonyWin_DrawABuilding(void)
{
    struct building_site_case site;

    read_exactly(&site, sizeof site);
    put_a_building_site(&site);
    ColonyWin_DrawABuilding((void *)drawn_window, drawn.numbers[1], drawn.numbers[2],
                            drawn.numbers[3], drawn.numbers[4]);
    drawn_result = (i16)g_cur_colony_idx;
    second_drawn_result = (i16)(g_cur_colony_rec - g_colonies);
    write_i16(g_draw_labels);
}
static void run_ColonyWin_DrawABuilding_cases(void) { run_drawn_cases(draw_ColonyWin_DrawABuilding); }

/* ColonyWin_DrawBuildings
 * The colony and its buildings are put in as for ColonyWin_DrawABuilding, the building given
 * being the one with a job and a lesser level; then the sites. The ground of each kind of
 * site is the program's own, as for ColonyWin_DrawATree.
 * numbers, more and the site: as for ColonyWin_DrawABuilding
 * then: for each of the fifteen places its building, a signed byte; where it is, across and
 * down, 16-bit each; its kind, a byte; and, 16-bit, whether the sites are shown at once.
 * answer's numbers: the colony the game was last asked for, and the record that is current;
 * then whether counts are drawn over rows afterwards. */
#define SITE_PLACES 15

struct building_sites_case {
    signed char buildings[SITE_PLACES];
    Pos places[SITE_PLACES];
    unsigned char kinds[SITE_PLACES];
    i16 shown_at_once;
} __attribute__((packed));

extern void ColonyWin_DrawBuildings(void *window, int redraw);

static void draw_ColonyWin_DrawBuildings(void)
{
    struct building_site_case site;
    struct building_sites_case sites;

    read_exactly(&site, sizeof site);
    read_exactly(&sites, sizeof sites);
    put_a_building_site(&site);
    __builtin_memcpy(g_site_ground, program_site_grounds, sizeof program_site_grounds);
    __builtin_memcpy(g_site_building, sites.buildings, sizeof sites.buildings);
    __builtin_memcpy(g_site_pos, sites.places, sizeof sites.places);
    __builtin_memcpy(g_site_kind, sites.kinds, sizeof sites.kinds);
    ColonyWin_DrawBuildings((void *)drawn_window, sites.shown_at_once);
    drawn_result = (i16)g_cur_colony_idx;
    second_drawn_result = (i16)(g_cur_colony_rec - g_colonies);
    write_i16(g_draw_labels);
}
static void run_ColonyWin_DrawBuildings_cases(void) { run_drawn_cases(draw_ColonyWin_DrawBuildings); }

__attribute__((weak)) Sprite g_flag_art[0x12];
__attribute__((weak)) Sprite g_flag_sprite;
__attribute__((weak)) Sprite g_icon_sprite;
__attribute__((weak)) GRPort g_icon_port;

/* The system answers the scale pictures are drawn at with the case's pair. */
__attribute__((weak)) void GetGlobalSpriteScale(int *numerator, int *denominator)
{
    note_call(GET_SPRITE_SCALE, 0);
    *numerator = given.pair[0];
    *denominator = given.pair[1];
}

__attribute__((weak)) void GRPort_FillColor_all(GRPort *port, int color)
{
    note_call(FILL_PORT, port->win)->numbers[0] = color;
}

/* Pictures are told apart by their numbers, the left of their bounds; the system's own
 * work on their pixels is not imitated. */
__attribute__((weak)) void Sprite_CopyTo(Sprite *from, Sprite *onto)
{
    struct noted_call *note = note_call(COPY_SPRITE_ONTO, 0);

    note->numbers[0] = onto->bounds.left;
    note->long_number = (far_ref)from->bounds.left;
}

__attribute__((weak)) void Sprite_ChangeColor(Sprite *sprite, unsigned char from, unsigned char to)
{
    struct noted_call *note = note_call(CHANGE_SPRITE_COLOR, 0);

    note->numbers[0] = from;
    note->numbers[1] = to;
    note->long_number = (far_ref)sprite->bounds.left;
}

__attribute__((weak)) void Sprite_SetHotSpot(Sprite *sprite, int x, int y)
{
    struct noted_call *note = note_call(SET_HOT_SPOT, 0);

    note->numbers[0] = x;
    note->numbers[1] = y;
    note->long_number = (far_ref)sprite->bounds.left;
}

/* The system answers a picture's hot spot as the right and bottom of its area: noted with
 * the picture's number. */
__attribute__((weak)) void Sprite_GetHotSpot(Sprite *sprite, int *x, int *y)
{
    note_call(GET_HOT_SPOT, 0)->long_number = (far_ref)sprite->bounds.left;
    *x = sprite->area.right;
    *y = sprite->area.bottom;
}

#define FIRST_FLAG_NUMBER 0x100
#define FLAG_SPRITE_NUMBER 0x200
#define ICON_SPRITE_NUMBER 0x201
#define ICON_PORT_SURFACE 0x5050
#define UNIT_KINDS 24
#define FLAGS 0x12
#define NO_SECOND_UNIT 0
#define SECOND_UNIT_BELOW 1
#define SECOND_UNIT_ABOVE 2
static const char ORDER_LETTERS[13] = "-SFTGLBPRX+W7";

/* case:   numbers: [kind | owner byte<<8, orders | mission<<8, flags,
 *                   PieceDraw's mode or the map window's zoom,
 *                   cargo count | counter<<8, x | y<<8] of the unit drawn, unit 0
 *         more:    [condition | defence of every kind<<8, view nation,
 *                   reveal all | control of every power<<8, game flags, debug flags,
 *                   scale numerator, scale denominator,
 *                   second unit's kind | where it is<<8, second unit's owner byte,
 *                   map width | height<<8]
 * answer: none of the numbers; the calls */
static void put_piece_case(void)
{
    Unit *drawn_unit = &g_units[0];
    Unit *second_unit = &g_units[1];
    int second_place = high_byte(drawn.more[7]);
    int kind;
    int nation;
    int flag;

    for (kind = 0; kind < UNIT_KINDS; kind++) {
        g_unit_types[kind].icon = (unsigned char)kind;
        g_unit_types[kind].defence = (unsigned char)high_byte(drawn.more[0]);
    }
    for (nation = 0; nation < EUROPEAN_NATIONS; nation++) {
        g_nation_colour[nation] = (unsigned char)(0x20 + nation);
        g_nation_text[nation].control = (signed char)high_byte(drawn.more[2]);
    }
    for (nation = 0; nation < 8; nation++)
        g_tribe_colour[nation] = (unsigned char)(0x40 + nation);
    __builtin_memcpy(g_order_letter, ORDER_LETTERS, sizeof ORDER_LETTERS);
    for (flag = 0; flag < FLAGS; flag++) {
        __builtin_memset(&g_flag_art[flag], 0, sizeof g_flag_art[flag]);
        g_flag_art[flag].bounds.left = FIRST_FLAG_NUMBER + flag;
    }
    __builtin_memset(&g_flag_sprite, 0, sizeof g_flag_sprite);
    g_flag_sprite.bounds.left = FLAG_SPRITE_NUMBER;
    __builtin_memset(&g_icon_sprite, 0, sizeof g_icon_sprite);
    g_icon_sprite.bounds.left = ICON_SPRITE_NUMBER;
    g_icon_port.win = (void *)ICON_PORT_SURFACE;

    g_game.view_nation = drawn.more[1];
    g_game.reveal_all = low_byte(drawn.more[2]);
    g_game.game_flags = drawn.more[3];
    g_debug_flags = drawn.more[4];
    given.pair[0] = drawn.more[5];
    given.pair[1] = drawn.more[6];
    g_map_size.w = low_byte(drawn.more[9]);
    g_map_size.h = high_byte(drawn.more[9]);

    __builtin_memset(drawn_unit, 0, sizeof *drawn_unit);
    drawn_unit->type = (unsigned char)low_byte(drawn.numbers[0]);
    drawn_unit->flags = (unsigned char)high_byte(drawn.numbers[0]);
    drawn_unit->orders = (unsigned char)low_byte(drawn.numbers[1]);
    drawn_unit->mission = (signed char)high_byte(drawn.numbers[1]);
    drawn_unit->cargo_count = (unsigned char)low_byte(drawn.numbers[4]);
    drawn_unit->counter = (unsigned char)high_byte(drawn.numbers[4]);
    drawn_unit->x = (unsigned char)low_byte(drawn.numbers[5]);
    drawn_unit->y = (unsigned char)high_byte(drawn.numbers[5]);
    drawn_unit->flags2 = (unsigned char)low_byte(drawn.more[0]);
    drawn_unit->link = -1;
    drawn_unit->link2 = -1;
    *second_unit = *drawn_unit;
    second_unit->type = (unsigned char)low_byte(drawn.more[7]);
    second_unit->flags = (unsigned char)drawn.more[8];
    if (second_place == SECOND_UNIT_BELOW) {
        drawn_unit->link2 = 1;
        second_unit->link = 0;
    }
    if (second_place == SECOND_UNIT_ABOVE) {
        drawn_unit->link = 1;
        second_unit->link2 = 0;
    }
}

static void draw_PieceDraw(void)
{
    put_piece_case();
    PieceDraw((GRPort *)drawn_window, 0, drawn.numbers[2], drawn.inside[0], drawn.inside[1], 0,
              drawn.numbers[3]);
}
static void run_PieceDraw_cases(void)
{
    run_drawn_cases(draw_PieceDraw);
}

#define PIECE_WITH_BOYCOTT 100

static void draw_PieceDraw_noport(void)
{
    put_piece_case();
    __builtin_memcpy(&g_map_window, drawn_window, sizeof g_map_window);
    g_map_window.zoom = drawn.numbers[3];
    PieceDraw_noport(0, drawn.numbers[2], drawn.inside[0], drawn.inside[1], 0, PIECE_WITH_BOYCOTT);
}
static void run_PieceDraw_noport_cases(void)
{
    run_drawn_cases(draw_PieceDraw_noport);
}

/* GenerateUnitStack
 * The unit drawn is unit 0, set up as for PieceDraw on a map of more[9]'s size; the map window
 * is the case's window, at the zoom of the fourth number. Then come: the two flags; the first
 * column and row on the screen; the width and height of a square; the height of a unit's
 * picture; the feature | holder<<8 bytes of the unit's square; the colonies recorded; and the
 * column | row<<8 of the first of them. The second colony is on the unit's square. */
struct unit_stack_case {
    i16 active;
    i16 blink;
    i16 first_column;
    i16 first_row;
    i16 square_width;
    i16 square_height;
    i16 picture_height;
    i16 feature_and_holder;
    i16 colony_count;
    i16 first_colony_place;
};

#define STACK_MAP_COLUMNS 40
#define STACK_MAP_ROWS 70

static unsigned char stack_features[STACK_MAP_COLUMNS * STACK_MAP_ROWS];
static unsigned char stack_holders[STACK_MAP_COLUMNS * STACK_MAP_ROWS];

static void set_up_unit_stack(struct unit_stack_case *given_stack)
{
    struct unit_stack_case stack = *given_stack;
    int x;
    int y;

    put_piece_case();
    __builtin_memcpy(&g_map_window, drawn_window, sizeof g_map_window);
    g_map_window.zoom = drawn.numbers[3];
    __builtin_memset(stack_features, 0, sizeof stack_features);
    __builtin_memset(stack_holders, 0, sizeof stack_holders);
    g_plane1 = stack_features;
    g_plane2 = stack_holders;
    x = g_units[0].x;
    y = g_units[0].y;
    if (x < STACK_MAP_COLUMNS && y < STACK_MAP_ROWS) {
        stack_features[y * STACK_MAP_COLUMNS + x] = (unsigned char)low_byte(stack.feature_and_holder);
        stack_holders[y * STACK_MAP_COLUMNS + x] = (unsigned char)high_byte(stack.feature_and_holder);
    }
    __builtin_memset(&g_colonies[0], 0, 2 * sizeof g_colonies[0]);
    g_colonies[0].x = (unsigned char)low_byte(stack.first_colony_place);
    g_colonies[0].y = (unsigned char)high_byte(stack.first_colony_place);
    g_colonies[1].x = (unsigned char)x;
    g_colonies[1].y = (unsigned char)y;
    g_game.colony_count = stack.colony_count;
    g_view_x0 = stack.first_column;
    g_view_y0 = stack.first_row;
    g_tile_w = stack.square_width;
    g_tile_h = stack.square_height;
    g_icon_h = stack.picture_height;
}

static void draw_GenerateUnitStack(void)
{
    struct unit_stack_case stack;

    read_exactly(&stack, sizeof stack);
    set_up_unit_stack(&stack);
    GenerateUnitStack(0, stack.active, stack.blink);
}
static void run_GenerateUnitStack_cases(void)
{
    run_drawn_cases(draw_GenerateUnitStack);
}

/* GenerateActiveUnit
 * As GenerateUnitStack, with unit 0 selected; the two flags are whether the selected unit
 * blinks and the routine's own flag. */
static void draw_GenerateActiveUnit(void)
{
    struct unit_stack_case stack;

    read_exactly(&stack, sizeof stack);
    set_up_unit_stack(&stack);
    g_game.selected_unit = 0;
    g_unit_blinking = stack.active;
    GenerateActiveUnit(stack.blink);
}
static void run_GenerateActiveUnit_cases(void)
{
    run_drawn_cases(draw_GenerateActiveUnit);
}

/* GenerateUnit
 * As GenerateUnitStack, the first flag being whether the selected unit blinks. Then come: the
 * unit drawn; the unit selected; the units there are; the nation whose turn it is; the view
 * mode; the autoplay and debug flags; the moves of every unit kind; and the column | row<<8
 * of unit 1. */
struct unit_case {
    struct unit_stack_case stack;
    i16 drawn_unit;
    i16 selected_unit;
    i16 unit_count;
    i16 turn_nation;
    i16 view_mode;
    i16 autoplay;
    i16 debug_mode;
    i16 kind_moves;
    i16 second_place;
};

static void set_up_unit(struct unit_case *given_unit)
{
    struct unit_case unit = *given_unit;
    int kind;

    set_up_unit_stack(&unit.stack);
    g_unit_blinking = unit.stack.active;
    g_units[1].x = (unsigned char)low_byte(unit.second_place);
    g_units[1].y = (unsigned char)high_byte(unit.second_place);
    for (kind = 0; kind < UNIT_KINDS; kind++)
        g_unit_types[kind].moves = (unsigned char)unit.kind_moves;
    g_game.selected_unit = unit.selected_unit;
    g_game.unit_count = unit.unit_count;
    g_game.turn_nation = unit.turn_nation;
    g_game.view_mode = unit.view_mode;
    g_autoplay = unit.autoplay;
    g_debug_mode = (char)unit.debug_mode;
}

static void draw_GenerateUnit(void)
{
    struct unit_case unit;

    read_exactly(&unit, sizeof unit);
    set_up_unit(&unit);
    GenerateUnit(unit.drawn_unit);
}
static void run_GenerateUnit_cases(void)
{
    run_drawn_cases(draw_GenerateUnit);
}

/* GenerateUnitsRegion
 * As GenerateUnit, whose unit drawn is not used. Then come: the rectangle's first column and
 * row, and its columns and rows; the view's first column and row, and its last; the site
 * bytes of unit 0's square | unit 1's square<<8; and the nation viewing. */
struct units_region_case {
    struct unit_case unit;
    i16 rectangle[4];
    i16 view[4];
    i16 sites;
    i16 viewer;
};

static unsigned char stack_sites[STACK_MAP_COLUMNS * STACK_MAP_ROWS];

static void put_unit_site(int unit, unsigned char site)
{
    int x = g_units[unit].x;
    int y = g_units[unit].y;

    if (x < STACK_MAP_COLUMNS && y < STACK_MAP_ROWS)
        stack_sites[y * STACK_MAP_COLUMNS + x] = site;
}

static void set_up_units_region(struct units_region_case *given_region)
{
    struct units_region_case region = *given_region;

    set_up_unit(&region.unit);
    __builtin_memset(stack_sites, 0, sizeof stack_sites);
    g_plane3 = stack_sites;
    put_unit_site(0, (unsigned char)low_byte(region.sites));
    put_unit_site(1, (unsigned char)high_byte(region.sites));
    g_view_x0 = region.view[0];
    g_view_y0 = region.view[1];
    g_view_x1 = region.view[2];
    g_view_y1 = region.view[3];
    g_game.view_nation = region.viewer;
}

static void draw_GenerateUnitsRegion(void)
{
    struct units_region_case region;

    read_exactly(&region, sizeof region);
    set_up_units_region(&region);
    GenerateUnitsRegion(region.rectangle[0], region.rectangle[1], region.rectangle[2],
                        region.rectangle[3]);
}
static void run_GenerateUnitsRegion_cases(void)
{
    run_drawn_cases(draw_GenerateUnitsRegion);
}

/* GenerateUnits
 * As GenerateUnitsRegion, whose rectangle is not used. Then come the view's columns and
 * rows (16-bit each). */
extern void GenerateUnits(void);

struct units_view_case {
    struct units_region_case region;
    i16 size[2];
};

static void draw_GenerateUnits(void)
{
    struct units_view_case view;

    read_exactly(&view, sizeof view);
    set_up_units_region(&view.region);
    g_view_w = view.size[0];
    g_view_h = view.size[1];
    GenerateUnits();
}
static void run_GenerateUnits_cases(void)
{
    run_drawn_cases(draw_GenerateUnits);
}

/* GameBrains_CursorUpdate
 * As GenerateUnitsRegion, whose rectangle is not used. Then come: which half of the blink
 * the map is in; and the cursor's column and row.
 * answer: the cursor's column and row after the update */
struct cursor_update_case {
    struct units_region_case region;
    i16 cycle_flag;
    i16 cursor[2];
};

static void draw_GameBrains_CursorUpdate(void)
{
    struct cursor_update_case update;

    read_exactly(&update, sizeof update);
    set_up_units_region(&update.region);
    g_cycle_flag = update.cycle_flag;
    g_cursor_x = update.cursor[0];
    g_cursor_y = update.cursor[1];
    GameBrains_CursorUpdate(0);
    drawn_result = g_cursor_x;
    second_drawn_result = g_cursor_y;
}
static void run_GameBrains_CursorUpdate_cases(void)
{
    run_drawn_cases(draw_GameBrains_CursorUpdate);
}

/* The system answers the clip of a drawing port with the desktop it is given. */
__attribute__((weak)) void GRPort_GetClip(GRPort *port, RECT *clip)
{
    note_call(GET_CLIP, port->win);
    clip->left = given.desktop[0];
    clip->top = given.desktop[1];
    clip->right = given.desktop[2];
    clip->bottom = given.desktop[3];
}

/* ColChild_DrawTitleBar
 * numbers: the port's height; the window's tile width and height; which title
 * more: the clip the system answers: left, top, right and bottom; the scale it answers */
static const char *const TITLE_BAR_TITLES[] = { "", "Map", "Colony of Jamestown" };

static void draw_ColChild_DrawTitleBar(void)
{
    ColChild *child = (ColChild *)drawn_window;
    int edge;

    ((GRPort *)drawn_window)->h = drawn.numbers[0];
    child->tile_w = drawn.numbers[1];
    child->tile_h = drawn.numbers[2];
    __builtin_memset(child->title, 0, sizeof child->title);
    __builtin_strcpy(child->title, TITLE_BAR_TITLES[drawn.numbers[3]]);
    for (edge = 0; edge < 4; edge++)
        given.desktop[edge] = drawn.more[edge];
    given.pair[0] = drawn.more[4];
    given.pair[1] = drawn.more[5];
    number_pictures(&g_background_tile, 1, BACKGROUND_TILE_PICTURE);
    ColChild_DrawTitleBar(child);
}
static void run_ColChild_DrawTitleBar_cases(void)
{
    run_drawn_cases(draw_ColChild_DrawTitleBar);
}

/* ColChild_OnSize: as ColChild_DrawTitleBar, with the window's event handled and the
 * preferences as for the placement cases, three placements in use, for windows 5, 1 and 9.
 * numbers: as for ColChild_DrawTitleBar; then the size code, which is also the window of
 *          the title button; whether the window has routines for a new size and to paint
 *          itself (low byte) and whether its placement is kept (high byte, signed).
 * more: as for ColChild_DrawTitleBar; then what the system answers for the window being
 *       maximized; the number the window's placement is kept under; the left and top of
 *       the window in its parent, which is 600 wide and 400 high.
 * answer's bytes first: the four edges of the window's client area, then the preferences'
 *       bytes afterwards. ColChild_DrawAll: the same. */
#define PLACED_FOR_SIZE_CASES 3
static const i16 WINDOWS_PLACED_FOR_SIZE_CASES[PLACED_FOR_SIZE_CASES] = { 5, 1, 9 };

static void handle_sized_child_event(void (*handle_event)(void))
{
    ColChild *child = (ColChild *)drawn_window;
    int entry;

    ((GRPort *)drawn_window)->h = drawn.numbers[0];
    child->tile_w = drawn.numbers[1];
    child->tile_h = drawn.numbers[2];
    __builtin_memset(child->title, 0, sizeof child->title);
    __builtin_strcpy(child->title, TITLE_BAR_TITLES[drawn.numbers[3]]);
    for (entry = 0; entry < 4; entry++)
        given.desktop[entry] = drawn.more[entry];
    given.pair[0] = drawn.more[4];
    given.pair[1] = drawn.more[5];
    number_pictures(&g_background_tile, 1, BACKGROUND_TILE_PICTURE);
    ((DlgControl *)child->btn)->hwnd = drawn.numbers[4];
    child->resize = low_byte(drawn.numbers[5]) ? (void *)take_new_size : 0;
    child->repaint = low_byte(drawn.numbers[5]) ? (void *)paint_again : 0;
    child->save_flag = (signed char)high_byte(drawn.numbers[5]);
    child->which = drawn.more[7];
    fill_with_pattern(&g_prefs_root, sizeof g_prefs_root, PREFS_SALT);
    g_prefs_root.count = PLACED_FOR_SIZE_CASES;
    for (entry = 0; entry < MOST_PLACEMENTS; entry++)
        g_prefs_root.windows[entry].id = entry < PLACED_FOR_SIZE_CASES
                                             ? WINDOWS_PLACED_FOR_SIZE_CASES[entry]
                                             : UNPLACED_WINDOW + entry;
    maximized_differs = 1;
    maximized_answer = drawn.more[6];
    window_size_differs = 1;
    window_size_answer[0] = drawn.more[8];
    window_size_answer[1] = drawn.more[9];
    window_size_answer[2] = drawn.more[8] + 600;
    window_size_answer[3] = drawn.more[9] + 400;
    g_current_window = drawn_window + PORT_DIALOG_BASE;
    handle_event();
    g_current_window = 0;
    maximized_differs = 0;
    window_size_differs = 0;
    write_exactly(&child->rect, sizeof child->rect);
    write_exactly(&g_prefs_root, sizeof g_prefs_root);
}
static void size_the_child(void) { ColChild_OnSize(drawn.numbers[4]); }
static void draw_ColChild_OnSize(void) { handle_sized_child_event(size_the_child); }
static void draw_ColChild_DrawAll(void) { handle_sized_child_event(ColChild_DrawAll); }
static void run_ColChild_OnSize_cases(void) { run_drawn_cases(draw_ColChild_OnSize); }
static void run_ColChild_DrawAll_cases(void) { run_drawn_cases(draw_ColChild_DrawAll); }

/* ColChild_DragIconMUp and ColChild_DragIconMove: the window whose event is handled is the
 * case's, its frame the case's inside. The port things are kept aside in while a picture is
 * dragged has the surface DRAG_KEEPER_SURFACE; the picture is the row picture the case
 * names.
 * numbers: the mouse's x and y; the keeper's area (left, top, right, bottom).
 * more: where the picture is (left, top, right, bottom); the picture; where the mouse was
 *       let go, across and down; whether the window was dropped on.
 * answer's bytes first: the keeper's area, where the picture is, where the mouse was let
 *       go and whether the window was dropped on (16-bit each). */
#define DRAG_KEEPER_SURFACE 0x0d0d0001u

static GRPort drag_keeper;

static void set_area(RECT *area, const i16 *edges)
{
    area->left = edges[0];
    area->top = edges[1];
    area->right = edges[2];
    area->bottom = edges[3];
}

static void write_area(const RECT *area)
{
    write_i16(area->left);
    write_i16(area->top);
    write_i16(area->right);
    write_i16(area->bottom);
}

static void drag_over_the_window(void (*handle)(int x, int y))
{
    ColChild *child = (ColChild *)drawn_window;

    __builtin_memset(&drag_keeper, 0, sizeof drag_keeper);
    drag_keeper.win = (void *)DRAG_KEEPER_SURFACE;
    g_drag_port = &drag_keeper;
    set_area(&g_drag_rect_src, &drawn.numbers[2]);
    set_area(&g_drag_rect_dst[0], &drawn.more[0]);
    g_drag_sprite = &g_icon_sprites[drawn.more[4]];
    g_drag_x = drawn.more[5];
    g_drag_y = drawn.more[6];
    child->dropped = drawn.more[7];
    g_current_window = drawn_window + PORT_DIALOG_BASE;
    handle(drawn.numbers[0], drawn.numbers[1]);
    g_current_window = 0;
    write_area(&g_drag_rect_src);
    write_area(&g_drag_rect_dst[0]);
    write_i16(g_drag_x);
    write_i16(g_drag_y);
    write_i16(child->dropped);
}
static void draw_ColChild_DragIconMUp(void) { drag_over_the_window(ColChild_DragIconMUp); }
/* ColChild_DragIcon
 * As for ColChild_DragIconMUp, and the picture dragged is the row picture more[4] names.
 * Before, the window's routines for the mouse moving, the left button going up and a left
 * click are DRAG_MARKS. The tasks handled while the picture is dragged are scripted: the
 * first does nothing, the second and third move the mouse to the frame's corner moved by
 * DRAG_MOVES, and the fourth lets the left button go up there; each calls the window's
 * routine for it only where that is the drag's own. Each task is noted with whether the
 * window has a routine for a left click. Past MOST_DRAG_TASKS tasks the window is dropped
 * on, to end a drag that never would. The system answers the scale pictures are drawn at
 * with the mouse's x and y.
 * answer's bytes first: where the mouse was let go from the frame's corner (16-bit each),
 * the window's three routines after (32-bit each), then as for ColChild_DragIconMUp. */
#define DRAG_MARK_MOVE 0x10481111u
#define DRAG_MARK_UP 0x10482222u
#define DRAG_MARK_CLICK 0x10483333u
#define MOST_DRAG_TASKS 8
static const i16 drag_moves[3][2] = { { 40, 30 }, { -5, 3 }, { -3, 21 } };
static int drag_tasks;

static void handle_the_drag_event(void *slot, void (*drag_handler)(int, int), const i16 *move)
{
    ColChild *child = (ColChild *)drawn_window;

    if (slot != (void *)drag_handler)
        return;
    g_current_window = drawn_window + PORT_DIALOG_BASE;
    drag_handler(child->rect.left + move[0], child->rect.top + move[1]);
    g_current_window = 0;
}

static void drag_task_handled(struct noted_call *note)
{
    ColChild *child = (ColChild *)drawn_window;
    EventTable *table = (EventTable *)(drawn_window + PORT_DIALOG_BASE + PORT_SCREEN_DSIZE);

    note->numbers[0] = table->on_lclick != 0;
    drag_tasks++;
    if (drag_tasks == 2 || drag_tasks == 3)
        handle_the_drag_event(table->on_mousemove, ColChild_DragIconMove,
                              drag_moves[drag_tasks - 2]);
    if (drag_tasks == 4)
        handle_the_drag_event(table->on_lbutton_up, ColChild_DragIconMUp, drag_moves[2]);
    if (drag_tasks > MOST_DRAG_TASKS)
        child->dropped = 1;
}

extern void ColChild_DragIcon(ColChild *child, Sprite *sprite, int unused1, int unused2,
                              int *x, int *y);

static void draw_ColChild_DragIcon(void)
{
    ColChild *child = (ColChild *)drawn_window;
    EventTable *table = (EventTable *)(drawn_window + PORT_DIALOG_BASE + PORT_SCREEN_DSIZE);
    int x = 0, y = 0;

    table->on_mousemove = (void *)DRAG_MARK_MOVE;
    table->on_lbutton_up = (void *)DRAG_MARK_UP;
    table->on_lclick = (void *)DRAG_MARK_CLICK;
    g_drag_x = drawn.more[5];
    g_drag_y = drawn.more[6];
    child->dropped = drawn.more[7];
    drag_tasks = 0;
    do_task_listener = drag_task_handled;
    given.pair[0] = drawn.numbers[0];
    given.pair[1] = drawn.numbers[1];
    ColChild_DragIcon(child, &g_icon_sprites[drawn.more[4]], 0, 0, &x, &y);
    given.pair[0] = given.pair[1] = 0;
    do_task_listener = 0;
    write_i16(x);
    write_i16(y);
    write_exactly(&table->on_mousemove, sizeof(far_ref));
    write_exactly(&table->on_lbutton_up, sizeof(far_ref));
    write_exactly(&table->on_lclick, sizeof(far_ref));
    write_area(&g_drag_rect_src);
    write_area(&g_drag_rect_dst[0]);
    write_i16(g_drag_x);
    write_i16(g_drag_y);
    write_i16(child->dropped);
}
static void run_ColChild_DragIcon_cases(void) { run_drawn_cases(draw_ColChild_DragIcon); }
static void draw_ColChild_DragIconMove(void) { drag_over_the_window(ColChild_DragIconMove); }
static void run_ColChild_DragIconMUp_cases(void) { run_drawn_cases(draw_ColChild_DragIconMUp); }
static void run_ColChild_DragIconMove_cases(void)
{
    run_drawn_cases(draw_ColChild_DragIconMove);
}

/* ColChild_DrawNonClient: as ColChild_DrawTitleBar; the client area is the case's inside. */
static void draw_ColChild_DrawNonClient(void)
{
    ColChild *child = (ColChild *)drawn_window;
    int edge;

    ((GRPort *)drawn_window)->h = drawn.numbers[0];
    child->tile_w = drawn.numbers[1];
    child->tile_h = drawn.numbers[2];
    __builtin_memset(child->title, 0, sizeof child->title);
    __builtin_strcpy(child->title, TITLE_BAR_TITLES[drawn.numbers[3]]);
    for (edge = 0; edge < 4; edge++)
        given.desktop[edge] = drawn.more[edge];
    number_pictures(&g_background_tile, 1, BACKGROUND_TILE_PICTURE);
    ColChild_DrawNonClient(child);
}
static void run_ColChild_DrawNonClient_cases(void)
{
    run_drawn_cases(draw_ColChild_DrawNonClient);
}

/* A picture is made of a size and a colour, and put over another at a place, noted as
 * Sprite_CopyTo is. The picture made is given no memory, so the original's own destructor
 * lets go of none. */
__attribute__((weak)) void Sprite_Init_wh(Sprite *sprite, int width, int height,
                                          unsigned char colour)
{
    struct noted_call *note = note_call(INIT_SPRITE_SIZED, 0);

    note->numbers[0] = width;
    note->numbers[1] = height;
    note->numbers[2] = colour;
    note->long_number = (far_ref)sprite->bounds.left;
}

/* A runner may give the pictures loaded a width, as the right of their area. */
static int (*picture_width_of)(int resource);
/* A runner that gives them a width may also give them a height, as the bottom of their area;
 * their bounds are then as wide and as high, from the resource at their left edge. */
static int (*picture_height_of)(int resource);

/* A picture loaded from the program's resources: noted, and marked with its resource as a
 * picture is numbered by the left edge of its bounds. It has no memory of its own, so its
 * destructor lets nothing go. */
__attribute__((weak)) void Sprite_Init(Sprite *sprite, int resource)
{
    __builtin_memset(sprite, 0, sizeof *sprite);
    sprite->bounds.left = resource;
    if (picture_width_of)
        sprite->area.right = picture_width_of(resource);
    if (picture_height_of) {
        sprite->area.bottom = picture_height_of(resource);
        sprite->bounds.right = resource + picture_width_of(resource);
        sprite->bounds.bottom = picture_height_of(resource);
    }
    note_call(INIT_SPRITE, 0)->numbers[0] = resource;
}

__attribute__((weak)) void Sprite_CopyOnto(Sprite *from, Sprite *onto, int x, int y)
{
    struct noted_call *note = note_call(COPY_SPRITE_ONTO_AT, 0);

    note->numbers[0] = onto->bounds.left;
    note->numbers[1] = x;
    note->numbers[2] = y;
    note->long_number = (far_ref)from->bounds.left;
}

/* FortDraw
 * The colony drawn is FORT_COLONY, named by one of FORT_NAMES, at the case's inside. The
 * map's port has its own surface.
 * numbers: the zoom; whether the population is shown | whether the name is<<8; the owner |
 *          the status<<8; the population | the fortification bits<<8; the population seen
 *          by the first two powers, a byte each; by the last two
 * more:    the view nation; whether the whole map is shown; the game flags; the player's
 *          nation; the mother country; the map's zoom; the width and height of a square;
 *          the text colour; which name
 * answer:  the population seen by each power, as it was given */
#define FORT_COLONY 1
#define MAP_PORT_SURFACE 0x6060
#define LAST_SEEN_LEVELS 0x05040302
static const char *const FORT_NAMES[] = { "", "Jamestown", "Saint Augustine de Flor" };

extern void FortDraw(GRPort *port, int colony, int x, int y, int zoom, int show_pop,
                     int show_name);

static void draw_FortDraw(void)
{
    Colony *colony = &g_colonies[FORT_COLONY];

    __builtin_memset(colony, 0, sizeof *colony);
    __builtin_strcpy(colony->name, FORT_NAMES[drawn.more[9]]);
    colony->nation = (unsigned char)low_byte(drawn.numbers[2]);
    colony->status = (unsigned char)high_byte(drawn.numbers[2]);
    colony->pop = (signed char)low_byte(drawn.numbers[3]);
    colony->flags[0] = (signed char)high_byte(drawn.numbers[3]);
    __builtin_memcpy(colony->hist_pop, &drawn.numbers[4], 2);
    __builtin_memcpy(colony->hist_pop + 2, &drawn.numbers[5], 2);
    *(long *)colony->hist_bld = LAST_SEEN_LEVELS;
    g_game.view_nation = drawn.more[0];
    g_game.reveal_all = drawn.more[1];
    g_game.game_flags = drawn.more[2];
    g_game.player_nation = drawn.more[3];
    g_game.mother_country_idx = drawn.more[4];
    g_zoom = drawn.more[5];
    g_tile_w = drawn.more[6];
    g_tile_h = drawn.more[7];
    g_text_colour = (unsigned char)drawn.more[8];
    __builtin_memset(&g_map_port, 0, sizeof g_map_port);
    g_map_port.win = (void *)MAP_PORT_SURFACE;
    FortDraw((GRPort *)drawn_window, FORT_COLONY, drawn.inside[0], drawn.inside[1],
             drawn.numbers[0], low_byte(drawn.numbers[1]), high_byte(drawn.numbers[1]));
    __builtin_memcpy(&drawn_result, colony->hist_pop, 2);
    __builtin_memcpy(&second_drawn_result, colony->hist_pop + 2, 2);
}
static void run_FortDraw_cases(void) { run_drawn_cases(draw_FortDraw); }

/* DrawColonies and DrawColoniesRegion
 * Each case is followed by COLONY_SLOTS colonies, each its column, row, owner, status,
 * population, fortification bits and the population seen by the four powers, a byte each;
 * then the sites of a map COLONY_MAP_COLUMNS wide and COLONY_MAP_ROWS high. Colonies are
 * named by their slot.
 * numbers: how many colonies there are; the first column and row of the part of the map
 *          drawn, and its columns and rows; the map window's zoom
 * more:    the first and last column and the first and last row the main window shows;
 *          the width and height of a square; the view nation; whether the whole map is
 *          shown; the map's zoom; the text colour
 * answer:  the populations seen, each byte weighted by its place, summed */
#define COLONY_SLOTS 6
#define COLONY_SLOT_BYTES 10
#define COLONY_MAP_COLUMNS 6
#define COLONY_MAP_ROWS 6
static const char *const SLOT_NAMES[COLONY_SLOTS] = {
    "Jamestown", "Plymouth", "Boston", "Saint Augustine de Flor", "", "Quebec",
};

static struct {
    unsigned char colonies[COLONY_SLOTS][COLONY_SLOT_BYTES];
    unsigned char sites[COLONY_MAP_COLUMNS * COLONY_MAP_ROWS];
} colonies_given;

extern void DrawColonies(GRPort *port);
extern void DrawColoniesRegion(int x0, int y0, int w, int h);

static void set_up_drawn_colonies(void)
{
    int slot;

    read_exactly(&colonies_given, sizeof colonies_given);
    for (slot = 0; slot < COLONY_SLOTS; slot++) {
        Colony *colony = &g_colonies[slot];
        const unsigned char *given_slot = colonies_given.colonies[slot];

        __builtin_memset(colony, 0, sizeof *colony);
        __builtin_strcpy(colony->name, SLOT_NAMES[slot]);
        colony->x = given_slot[0];
        colony->y = given_slot[1];
        colony->nation = given_slot[2];
        colony->status = given_slot[3];
        colony->pop = (signed char)given_slot[4];
        colony->flags[0] = (signed char)given_slot[5];
        __builtin_memcpy(colony->hist_pop, given_slot + 6, 4);
    }
    g_map_size.w = COLONY_MAP_COLUMNS;
    g_map_size.h = COLONY_MAP_ROWS;
    g_plane3 = colonies_given.sites;
    g_game.colony_count = drawn.numbers[0];
    g_map_window.zoom = drawn.numbers[5];
    g_view_x0 = drawn.more[0];
    g_view_x1 = drawn.more[1];
    g_view_y0 = drawn.more[2];
    g_view_y1 = drawn.more[3];
    g_tile_w = drawn.more[4];
    g_tile_h = drawn.more[5];
    g_game.view_nation = drawn.more[6];
    g_game.reveal_all = drawn.more[7];
    g_game.game_flags = 0;
    g_game.player_nation = 0;
    g_game.mother_country_idx = 0;
    g_zoom = drawn.more[8];
    g_text_colour = (unsigned char)drawn.more[9];
    __builtin_memset(&g_map_port, 0, sizeof g_map_port);
    g_map_port.win = (void *)MAP_PORT_SURFACE;
}

static i16 weighted_populations_seen(void)
{
    unsigned short sum = 0;
    int slot;
    int nation;

    for (slot = 0; slot < COLONY_SLOTS; slot++)
        for (nation = 0; nation < 4; nation++)
            sum += (unsigned char)g_colonies[slot].hist_pop[nation] * (slot * 4 + nation + 1);
    return (i16)sum;
}

static void draw_DrawColonies(void)
{
    set_up_drawn_colonies();
    DrawColonies((GRPort *)drawn_window);
    drawn_result = weighted_populations_seen();
}
static void run_DrawColonies_cases(void) { run_drawn_cases(draw_DrawColonies); }

static void draw_DrawColoniesRegion(void)
{
    set_up_drawn_colonies();
    DrawColoniesRegion(drawn.numbers[1], drawn.numbers[2], drawn.numbers[3], drawn.numbers[4]);
    drawn_result = weighted_populations_seen();
}
static void run_DrawColoniesRegion_cases(void) { run_drawn_cases(draw_DrawColoniesRegion); }

#define ROUTE_BYTES 74
#define FIRST_NATION_NAME_TEXT 40

extern void set_dest(int route);

static unsigned char route_given[ROUTE_BYTES];

/* Colony k is named SLOT_NAMES[k]; nation n's country is named by text
 * FIRST_NATION_NAME_TEXT + n.
 * numbers: the route, where its first row goes down, the nation on turn.
 * more after the case: the route's record.
 * answer's numbers: the stop left current. */
static void draw_ReportWin_TradeRoute1(void)
{
    int slot;

    read_exactly(route_given, sizeof route_given);
    for (slot = 0; slot < COLONY_SLOTS; slot++) {
        __builtin_memset(&g_colonies[slot], 0, sizeof g_colonies[slot]);
        __builtin_strcpy(g_colonies[slot].name, SLOT_NAMES[slot]);
    }
    for (slot = 0; slot < 4; slot++)
        g_nation_name_word[slot] = FIRST_NATION_NAME_TEXT + slot;
    g_game.turn_nation = drawn.numbers[2];
    __builtin_memcpy(&g_routes[drawn.numbers[0]], route_given, ROUTE_BYTES);
    set_dest(drawn.numbers[0]);
    g_route_stop = -1;
    ReportWin_TradeRoute1((ReportWin *)drawn_window, drawn.numbers[1]);
    drawn_result = g_route_stop;
}
static void run_ReportWin_TradeRoute1_cases(void) { run_drawn_cases(draw_ReportWin_TradeRoute1); }

/* ReportWin_TradeRoute2: on a report window whose dialog part has no controls yet. The
 * background tile is the first number given wide and the second tall, and the report has
 * made its close button already where the third is not nought. The system's buttons are
 * noted as its check boxes are.
 * answer before the drawn answer (16-bit each): whether a button was made, and of it: its
 * kind, id, whether it is the report's dialog part's, its area's edges, its handle, whether
 * it is the first of the dialog part's controls and the last, whether it takes the keyboard
 * first, its key, where the key's letter is, whether it is enabled, whether it calls
 * ReportWin_OnTradeRouteExtraClick and its colour; nought for each where none was made. */
#define CLOSE_BUTTON_MADE_BEFORE ((void *)0x0c105e00)
#define MADE_CLOSE_BUTTON_NUMBERS 16

extern unsigned (*init_button_listener)(RECT *area, SButton *made_for, const char *title,
                                        int shown);
extern void ReportWin_TradeRoute2(ReportWin *report);

static unsigned note_button_made(RECT *area, SButton *made_for, const char *title, int shown)
{
    note_text(note_control_made(INIT_BUTTON, area, made_for, shown), title);
    return (unsigned short)given.system_answer;
}

static void write_made_report_button(const SButton *button, const DialogWin *dialog, long action)
{
    int number;

    write_i16(button != 0);
    if (button == 0) {
        for (number = 0; number < MADE_CLOSE_BUTTON_NUMBERS; number++)
            write_i16(0);
        return;
    }
    write_i16(button->kind);
    write_i16(button->id);
    write_i16(button->win == (const char *)dialog);
    write_exactly(&button->rect, sizeof button->rect);
    write_i16(button->hwnd);
    write_i16((const void *)dialog->first_ctl == button);
    write_i16(button->next == 0);
    write_i16(button->initial_focus);
    write_i16(button->hotkey);
    write_i16(button->hotkey_pos);
    write_i16(button->enabled);
    write_i16(button->action == action);
    write_i16(button->colour);
}

static void draw_ReportWin_TradeRoute2(void)
{
    ReportWin *report = (ReportWin *)drawn_window;
    DialogWin *dialog = (DialogWin *)(drawn_window + PORT_DIALOG_BASE);
    void *made_before = drawn.numbers[2] != 0 ? CLOSE_BUTTON_MADE_BEFORE : 0;

    number_pictures(&g_background_tile, 1, BACKGROUND_TILE_PICTURE);
    g_background_tile.area.right = drawn.numbers[0];
    g_background_tile.area.bottom = drawn.numbers[1];
    dialog->first_ctl = 0;
    report->extra_btn = made_before;
    init_button_listener = note_button_made;
    ReportWin_TradeRoute2(report);
    init_button_listener = 0;
    write_made_report_button(report->extra_btn != made_before ? report->extra_btn : 0, dialog,
                             (long)ReportWin_OnTradeRouteExtraClick);
}
static void run_ReportWin_TradeRoute2_cases(void) { run_drawn_cases(draw_ReportWin_TradeRoute2); }

/* draw_colonies_view: as DrawColoniesRegion, over the part of the map the main window shows,
 * of numbers[3] columns and numbers[4] rows. */
extern void draw_colonies_view(void);

static void draw_draw_colonies_view(void)
{
    set_up_drawn_colonies();
    g_view_w = drawn.numbers[3];
    g_view_h = drawn.numbers[4];
    draw_colonies_view();
    drawn_result = weighted_populations_seen();
}
static void run_draw_colonies_view_cases(void) { run_drawn_cases(draw_draw_colonies_view); }

/* A child window's caption is set over the title it had.
 * numbers: as ColChild_DrawTitleBar's; which caption
 * more: as ColChild_DrawTitleBar's
 * answer: the window's title buffer, each byte weighted by its place, summed */
static const char *const CAPTIONS[] = {
    "", "Area Map", "Colony of Jamestown",
    "A caption of 127 bytes, the most a child window keeps with the zero byte that ends it, "
    "stands in for the longest the game sets.",
};

extern void win_set_caption_1048_d48b(ColChild *window, char *caption);
extern void set_window_caption(ColChild *window, char *caption);
extern void win_set_caption_1008_cf0f(char *window, char *caption);
extern void game_win_set_text_1010_e756(ColChild *window, char *caption);
extern void game_win_set_text_1038_dffc(ColChild *window, char *caption);

static i16 weighted_title(const ColChild *child)
{
    unsigned short sum = 0;
    int place;

    for (place = 0; place < (int)sizeof child->title; place++)
        sum += (unsigned char)child->title[place] * (place + 1);
    return (i16)sum;
}

static ColChild *set_up_titled_child(void)
{
    ColChild *child = (ColChild *)drawn_window;
    int edge;

    ((GRPort *)drawn_window)->h = drawn.numbers[0];
    child->tile_w = drawn.numbers[1];
    child->tile_h = drawn.numbers[2];
    __builtin_memset(child->title, 0, sizeof child->title);
    __builtin_strcpy(child->title, TITLE_BAR_TITLES[drawn.numbers[3]]);
    for (edge = 0; edge < 4; edge++)
        given.desktop[edge] = drawn.more[edge];
    given.pair[0] = drawn.more[4];
    given.pair[1] = drawn.more[5];
    number_pictures(&g_background_tile, 1, BACKGROUND_TILE_PICTURE);
    return child;
}

#define CAPTION_RUNNER(routine, window_type)                                                  \
    static void draw_##routine(void)                                                          \
    {                                                                                         \
        ColChild *child = set_up_titled_child();                                              \
                                                                                              \
        routine((window_type)drawn_window, (char *)CAPTIONS[drawn.numbers[4]]);               \
        drawn_result = weighted_title(child);                                                 \
    }                                                                                         \
    static void run_##routine##_cases(void) { run_drawn_cases(draw_##routine); }

CAPTION_RUNNER(win_set_caption_1048_d48b, ColChild *)
CAPTION_RUNNER(set_window_caption, ColChild *)
CAPTION_RUNNER(win_set_caption_1008_cf0f, char *)
CAPTION_RUNNER(game_win_set_text_1010_e756, ColChild *)
CAPTION_RUNNER(game_win_set_text_1038_dffc, ColChild *)

/* set_map_caption_area_map: as the caption cases, on the game's map window, whose title is
 * the game's own whatever caption the case names. */
extern void set_map_caption_area_map(void);
static void draw_set_map_caption_area_map(void)
{
    ColChild *child = set_up_titled_child();

    __builtin_strcpy(g_area_map_str, "Area Map");
    __builtin_memcpy(&g_map_window, drawn_window, PORT_SIZEOF_COLCHILD);
    set_map_caption_area_map();
    __builtin_memcpy(drawn_window, &g_map_window, PORT_SIZEOF_COLCHILD);
    drawn_result = weighted_title(child);
}
static void run_set_map_caption_area_map_cases(void)
{
    run_drawn_cases(draw_set_map_caption_area_map);
}

/* EuropeWin_DrawTitle
 * Every power's port is text 0x10 on, its country text 0x14 on, the seasons are texts 0x18
 * and 0x19, and the colony screen's titles texts 0x20 on.
 * numbers: as ColChild_DrawTitleBar's; the title bar's message timer; the power shown
 * more:    as ColChild_DrawTitleBar's; the season | the tax rate<<8; the year; the gold, its
 *          low and high halves
 * answer:  the window's title buffer, each byte weighted by its place, summed */
#define FIRST_HOME_PORT_TEXT 0x10
#define FIRST_COUNTRY_TEXT 0x14
#define FIRST_SEASON_TEXT 0x18
#define FIRST_COLONY_TITLE_TEXT 0x20
#define COLONY_TITLES 10

extern void EuropeWin_DrawTitle(void *window);

static ColChild *set_up_europe_title(void)
{
    ColChild *child = set_up_titled_child();
    i16 *shown_nation = (i16 *)(drawn_window + PORT_SIZEOF_COLCHILD);
    Nation *nation;
    int index;

    for (index = 0; index < 4; index++) {
        g_nation_name_word[index] = FIRST_HOME_PORT_TEXT + index;
        g_nation_name[index] = FIRST_COUNTRY_TEXT + index;
    }
    g_season_word[0] = FIRST_SEASON_TEXT;
    g_season_word[1] = FIRST_SEASON_TEXT + 1;
    for (index = 0; index < COLONY_TITLES; index++)
        g_ctitle_word[index] = FIRST_COLONY_TITLE_TEXT + index;
    child->msg_timer = drawn.numbers[4];
    *shown_nation = drawn.numbers[5];
    g_game.season = low_byte(drawn.more[6]);
    g_game.year = drawn.more[7];
    __builtin_memset(g_nations, 0, 4 * sizeof g_nations[0]);
    nation = &g_nations[drawn.numbers[5]];
    nation->tax = (signed char)high_byte(drawn.more[6]);
    nation->gold = (long)(unsigned short)drawn.more[8] | (long)drawn.more[9] << 16;
    return child;
}
static void draw_EuropeWin_DrawTitle(void)
{
    ColChild *child = set_up_europe_title();

    EuropeWin_DrawTitle((void *)drawn_window);
    drawn_result = weighted_title(child);
}
static void run_EuropeWin_DrawTitle_cases(void) { run_drawn_cases(draw_EuropeWin_DrawTitle); }

/* The game's own Europe screen, which the routines given no window work on: it holds the
 * drawn window's bytes while such a routine runs. The header declares it only for C++. */
__attribute__((weak)) char europe_screen_object[SCREEN_OBJECT_BYTES] __asm__("g_europe_win");

static void run_on_a_game_window(void *game_window, unsigned bytes, void (*routine)(void))
{
    __builtin_memcpy(game_window, drawn_window, bytes);
    routine();
    __builtin_memcpy(drawn_window, game_window, bytes);
}

/* europe_redraw_status: as EuropeWin_DrawTitle, on the game's Europe screen. */
extern void europe_redraw_status(void);
static void draw_europe_redraw_status(void)
{
    ColChild *child = set_up_europe_title();

    run_on_a_game_window(europe_screen_object, sizeof europe_screen_object, europe_redraw_status);
    drawn_result = weighted_title(child);
}
static void run_europe_redraw_status_cases(void) { run_drawn_cases(draw_europe_redraw_status); }

/* ColonyWin_DrawTitle
 * Every kind of goods' word is text 0x28 on, and the word for a location text 0x3f; the
 * seasons and the colony screen's titles are as for EuropeWin_DrawTitle. The colony is one of
 * TITLED_COLONIES, named by its slot, on a map COLONY_MAP_COLUMNS wide and COLONY_MAP_ROWS
 * high. Each case is followed by colony_title_given.
 * numbers: as ColChild_DrawTitleBar's; the title bar's message timer; the colony shown
 * more:    as ColChild_DrawTitleBar's
 * answer:  the window's title buffer, each byte weighted by its place, summed; the colony
 *          asked for last, which is COLONY_REQUESTED_BEFORE_THE_TITLE before */
#define TITLED_COLONIES 4
#define COLONY_REQUESTED_BEFORE_THE_TITLE -7
#define FIRST_GOODS_NAME_TEXT 0x28
#define GOODS_NAME_WORDS 20
#define LOCATION_TEXT 0x3f

static struct {
    i16 season, year, scout_visit, gold_low, gold_high;
    unsigned char owner, control, debug_mode, planning_flags, planning_counts[4];
    unsigned char column, row;
    unsigned char region_states[4][16];
    unsigned char resource_values[14];
    unsigned char terrain[COLONY_MAP_COLUMNS * COLONY_MAP_ROWS];
    unsigned char continents[COLONY_MAP_COLUMNS * COLONY_MAP_ROWS];
} colony_title_given;

extern void ColonyWin_DrawTitle(void *window);

static ColChild *set_up_colony_title(void)
{
    ColChild *child = set_up_titled_child();
    Colony *colony = &g_colonies[drawn.numbers[5]];
    Nation *owner;
    int index;

    read_exactly(&colony_title_given, sizeof colony_title_given);
    g_season_word[0] = FIRST_SEASON_TEXT;
    g_season_word[1] = FIRST_SEASON_TEXT + 1;
    for (index = 0; index < COLONY_TITLES; index++)
        g_ctitle_word[index] = FIRST_COLONY_TITLE_TEXT + index;
    for (index = 0; index < GOODS_NAME_WORDS; index++)
        g_goods_name_word[index] = FIRST_GOODS_NAME_TEXT + index;
    __builtin_memcpy(g_resource_value, colony_title_given.resource_values, 14);
    g_misc_words[MISC_LOCATION] = LOCATION_TEXT;
    __builtin_memcpy(g_region_state, colony_title_given.region_states,
                     sizeof colony_title_given.region_states);
    g_map_size.w = COLONY_MAP_COLUMNS;
    g_map_size.h = COLONY_MAP_ROWS;
    g_plane0 = colony_title_given.terrain;
    g_plane2 = colony_title_given.continents;
    __builtin_memset(g_nation_text, 0, 4 * sizeof g_nation_text[0]);
    g_nation_text[colony_title_given.owner].control = colony_title_given.control;
    g_scout_visit = colony_title_given.scout_visit;
    g_debug_mode = (char)colony_title_given.debug_mode;
    g_game.season = colony_title_given.season;
    g_game.year = colony_title_given.year;
    g_game.colony_count = TITLED_COLONIES;
    __builtin_memset(g_nations, 0, 4 * sizeof g_nations[0]);
    owner = &g_nations[colony_title_given.owner];
    owner->gold = (long)(unsigned short)colony_title_given.gold_low
                  | (long)colony_title_given.gold_high << 16;
    __builtin_memset(colony, 0, sizeof *colony);
    __builtin_strcpy(colony->name, SLOT_NAMES[drawn.numbers[5]]);
    colony->x = colony_title_given.column;
    colony->y = colony_title_given.row;
    colony->nation = colony_title_given.owner;
    colony->ai_flags = colony_title_given.planning_flags;
    __builtin_memcpy(&colony->ai_idle_turns, colony_title_given.planning_counts, 4);
    child->msg_timer = drawn.numbers[4];
    __builtin_memcpy(drawn_window + COLONY_SCREEN_COLONY_OFFSET, &drawn.numbers[5], 2);
    g_cur_colony_idx = COLONY_REQUESTED_BEFORE_THE_TITLE;
    return child;
}
static void draw_ColonyWin_DrawTitle(void)
{
    ColChild *child = set_up_colony_title();

    ColonyWin_DrawTitle((void *)drawn_window);
    drawn_result = weighted_title(child);
    second_drawn_result = g_cur_colony_idx;
}
static void run_ColonyWin_DrawTitle_cases(void) { run_drawn_cases(draw_ColonyWin_DrawTitle); }

/* colony_window_draw_status: as ColonyWin_DrawTitle, on the game's colony window, whose
 * storage window_refs.c gives at the colony window's size. */
#define COLONY_SCREEN_BYTES 0xa14
extern char colony_screen_object[] __asm__("g_colony_window");
extern void colony_window_draw_status(void);
static void draw_colony_window_draw_status(void)
{
    ColChild *child = set_up_colony_title();

    run_on_a_game_window(colony_screen_object, COLONY_SCREEN_BYTES, colony_window_draw_status);
    drawn_result = weighted_title(child);
    second_drawn_result = g_cur_colony_idx;
}
static void run_colony_window_draw_status_cases(void)
{
    run_drawn_cases(draw_colony_window_draw_status);
}


/* EuropeWin_DrawTransitUnit
 * The unit drawn is set up as for PieceDraw; the window's client area is the case's inside.
 * Then come: the ship's number in the rows; where the lane starts; how many quarter-size
 * ships the rows hold; the gap between full-size ships; the outline colour; the power whose
 * Europe the screen shows | the goods in the unit's first hold<<8; the left of every row
 * picture's area, which can be past its right.
 * answer: the ship's number in the rows after it is counted */
struct transit_unit_case {
    i16 ship_number;
    i16 lane_x;
    i16 quarter_size_ships;
    i16 full_size_gap;
    i16 outline;
    i16 nation_and_goods;
    i16 picture_left;
};

static void draw_EuropeWin_DrawTransitUnit(void)
{
    struct transit_unit_case transit;
    i16 *shown_nation = (i16 *)(drawn_window + PORT_SIZEOF_COLCHILD);
    int ship_number;
    int picture;

    read_exactly(&transit, sizeof transit);
    put_piece_case();
    for (picture = 0; picture < ROW_PICTURES; picture++)
        g_icon_sprites[picture].area.left = transit.picture_left;
    g_units[0].cargo[0] = (unsigned char)high_byte(transit.nation_and_goods);
    *shown_nation = low_byte(transit.nation_and_goods);
    ship_number = transit.ship_number;
    EuropeWin_DrawTransitUnit((void *)drawn_window, 0, transit.lane_x,
                              transit.quarter_size_ships, transit.full_size_gap, &ship_number,
                              transit.outline);
    drawn_result = (i16)ship_number;
}
static void run_EuropeWin_DrawTransitUnit_cases(void)
{
    run_drawn_cases(draw_EuropeWin_DrawTransitUnit);
}

/* EuropeWin_DrawLandUnit
 * The unit drawn is set up as for PieceDraw; the window's client area is the case's inside.
 * Then come: the unit's number on the docks; where the rows start; the outline colour; the
 * power whose Europe the screen shows | the goods in the unit's first hold<<8.
 * answer: the unit's number on the docks after it is counted */
struct land_unit_case {
    i16 unit_number;
    i16 row_x;
    i16 outline;
    i16 nation_and_goods;
};

static void draw_EuropeWin_DrawLandUnit(void)
{
    struct land_unit_case land;
    i16 *shown_nation = (i16 *)(drawn_window + PORT_SIZEOF_COLCHILD);
    int unit_number;

    read_exactly(&land, sizeof land);
    put_piece_case();
    g_units[0].cargo[0] = (unsigned char)high_byte(land.nation_and_goods);
    *shown_nation = low_byte(land.nation_and_goods);
    unit_number = land.unit_number;
    EuropeWin_DrawLandUnit((void *)drawn_window, 0, land.row_x, &unit_number, land.outline);
    drawn_result = (i16)unit_number;
}
static void run_EuropeWin_DrawLandUnit_cases(void) { run_drawn_cases(draw_EuropeWin_DrawLandUnit); }

/* EuropeWin_DrawUnits
 * The units are set up as for PieceDraw, unit 0 and unit 1, and the window's client area is
 * the case's inside. Then come: the power whose Europe the screen shows; the units there are;
 * the column | row<<8 of unit 0 and of unit 1; the unit picked on the docks; what is being
 * dragged; and whether the docks are shown at once. */
struct dock_units_case {
    i16 nation;
    i16 unit_count;
    i16 first_place;
    i16 second_place;
    i16 picked;
    i16 drag_mode;
    i16 shown_at_once;
};

static void draw_EuropeWin_DrawUnits(void)
{
    struct dock_units_case docks;
    i16 *shown_nation = (i16 *)(drawn_window + PORT_SIZEOF_COLCHILD);

    read_exactly(&docks, sizeof docks);
    EuropeWin_UpdateEurope((void *)drawn_window, 0, 0, 0, 0);
    last_copied_from->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    put_piece_case();
    *shown_nation = docks.nation;
    g_game.unit_count = docks.unit_count;
    g_units[0].x = (unsigned char)low_byte(docks.first_place);
    g_units[0].y = (unsigned char)high_byte(docks.first_place);
    g_units[1].x = (unsigned char)low_byte(docks.second_place);
    g_units[1].y = (unsigned char)high_byte(docks.second_place);
    g_land_unit_index = docks.picked;
    g_drag_mode = docks.drag_mode;
    EuropeWin_DrawUnits((void *)drawn_window, docks.shown_at_once);
}
static void run_EuropeWin_DrawUnits_cases(void) { run_drawn_cases(draw_EuropeWin_DrawUnits); }

/* Units 0 to units - 1, each past the first two a copy of unit 0 or unit 1, stacked one
 * below the other in that order. */
static void stack_a_column_of_copies(int units)
{
    int unit;

    for (unit = 0; unit < units; unit++) {
        if (unit >= 2)
            g_units[unit] = g_units[unit & 1];
        g_units[unit].link = (i16)(unit - 1);
        g_units[unit].link2 = (i16)(unit == units - 1 ? -1 : unit + 1);
    }
}

/* ColonyWin_DrawColonyShips
 * The units are set up as for PieceDraw, unit 0 and unit 1, then put off the map. Misc
 * words are numbered as number_the_misc_words does, and each kind of unit is named by the
 * stored text of its number. The colony screen names its colony as for
 * ColonyWin_DrawMarket. Then come: the colony; the column | row<<8 of its square; how many
 * units and how many carriers there are; the carrier chosen and the one highlighted;
 * whether a scout is visiting; whether the docks are shown at once; how many more units
 * stand below units 0 and 1, each a copy of one of them and with all of them stacked one
 * below the other (none leaves the two as PieceDraw stacks them); the width of the empty
 * hold's picture; the holds of each kind of unit; and the cargo count, cargo and holds'
 * bytes of unit 0 and of unit 1.
 * answer: the colony made current, by number and by record */
#define CARRIED_BYTES 10
#define CARRIED_AT 12

struct colony_ships_case {
    i16 colony;
    i16 square;
    i16 unit_count;
    i16 carrier_count;
    i16 chosen;
    i16 highlighted;
    i16 scout_visit;
    i16 shown_at_once;
    i16 fleet;
    i16 empty_hold_width;
    unsigned char kind_holds[UNIT_KINDS];
    unsigned char carried[2][CARRIED_BYTES];
} __attribute__((packed));

extern void ColonyWin_DrawColonyShips(void *window, int redraw);

#define EMPTY_HOLD_PICTURE 123

static void draw_ColonyWin_DrawColonyShips(void)
{
    struct colony_ships_case ships;
    int number_place = colony_number_place();
    int kind;
    int unit;

    read_exactly(&ships, sizeof ships);
    ColonyWin_UpdateColony((void *)drawn_window, 0, 0, 0, 0);
    last_copied_from->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    put_piece_case();
    *(i16 *)(drawn_window + number_place) = ships.colony;
    g_map_size.w = 0;
    g_map_size.h = 0;
    number_the_misc_words();
    for (kind = 0; kind < UNIT_KINDS; kind++) {
        g_unit_types[kind].name = (i16)kind;
        g_unit_types[kind].holds = ships.kind_holds[kind];
    }
    for (unit = 0; unit < 2; unit++)
        __builtin_memcpy((unsigned char *)&g_units[unit] + CARRIED_AT, ships.carried[unit],
                         CARRIED_BYTES);
    if (ships.fleet != 0)
        stack_a_column_of_copies(2 + ships.fleet);
    g_icon_sprites[EMPTY_HOLD_PICTURE].area.right = ships.empty_hold_width;
    g_game.colony_count = ships.colony + 1;
    __builtin_memset(&g_colonies[ships.colony], 0, sizeof g_colonies[0]);
    g_colonies[ships.colony].x = (unsigned char)low_byte(ships.square);
    g_colonies[ships.colony].y = (unsigned char)high_byte(ships.square);
    g_game.unit_count = ships.unit_count;
    g_carrier_count = ships.carrier_count;
    g_selected_carrier = ships.chosen;
    g_carrier_highlight = ships.highlighted;
    g_scout_visit = ships.scout_visit;
    ColonyWin_DrawColonyShips((void *)drawn_window, ships.shown_at_once);
    drawn_result = (i16)g_cur_colony_idx;
    second_drawn_result = (i16)(g_cur_colony_rec - g_colonies);
}
static void run_ColonyWin_DrawColonyShips_cases(void)
{
    run_drawn_cases(draw_ColonyWin_DrawColonyShips);
}


/* EuropeWin_DrawEuropeShips
 * The units are set up as for PieceDraw, unit 0 and unit 1, misc words are numbered as
 * number_the_misc_words does, and each kind of unit is named by the stored text of its
 * number. Then come: the power whose Europe the screen shows; the units there are; the
 * column | row<<8 of unit 0 and of unit 1; how many ships are in port; the ship chosen and
 * the one highlighted; what is being dragged; whether the ships are shown at once; how many
 * more units stand below units 0 and 1, each a copy of one of them and with all of them
 * stacked one below the other (none leaves the two as PieceDraw stacks them) (16-bit each);
 * the holds of each kind of unit; and the cargo count, cargo and holds' bytes of unit 0 and
 * of unit 1. */
struct europe_ships_case {
    i16 nation;
    i16 unit_count;
    i16 first_place;
    i16 second_place;
    i16 ships_in_port;
    i16 chosen;
    i16 highlighted;
    i16 drag_mode;
    i16 shown_at_once;
    i16 fleet;
    unsigned char kind_holds[UNIT_KINDS];
    unsigned char carried[2][CARRIED_BYTES];
} __attribute__((packed));

extern void EuropeWin_DrawEuropeShips(void *window, int redraw);

static void put_europe_ships_case(const struct europe_ships_case *given)
{
    struct europe_ships_case ships = *given;
    i16 *shown_nation = (i16 *)(drawn_window + PORT_SIZEOF_COLCHILD);
    int kind;
    int unit;

    put_piece_case();
    number_the_misc_words();
    for (kind = 0; kind < UNIT_KINDS; kind++) {
        g_unit_types[kind].name = (i16)kind;
        g_unit_types[kind].holds = ships.kind_holds[kind];
    }
    for (unit = 0; unit < 2; unit++)
        __builtin_memcpy((unsigned char *)&g_units[unit] + CARRIED_AT, ships.carried[unit],
                         CARRIED_BYTES);
    g_units[0].x = (unsigned char)low_byte(ships.first_place);
    g_units[0].y = (unsigned char)high_byte(ships.first_place);
    g_units[1].x = (unsigned char)low_byte(ships.second_place);
    g_units[1].y = (unsigned char)high_byte(ships.second_place);
    if (ships.fleet != 0)
        stack_a_column_of_copies(2 + ships.fleet);
    *shown_nation = ships.nation;
    g_game.unit_count = ships.unit_count;
    g_ships_in_port = ships.ships_in_port;
    g_europe_selected_ship = ships.chosen;
    g_europe_ship_highlight = ships.highlighted;
    g_drag_mode = ships.drag_mode;
}

static void draw_EuropeWin_DrawEuropeShips(void)
{
    struct europe_ships_case ships;

    read_exactly(&ships, sizeof ships);
    EuropeWin_UpdateEurope((void *)drawn_window, 0, 0, 0, 0);
    last_copied_from->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    put_europe_ships_case(&ships);
    EuropeWin_DrawEuropeShips((void *)drawn_window, ships.shown_at_once);
}
static void run_EuropeWin_DrawEuropeShips_cases(void)
{
    run_drawn_cases(draw_EuropeWin_DrawEuropeShips);
}

/* europe_change_mode
 * On the game's Europe screen, which holds the drawn window's bytes while the routine runs.
 * The ships and units are set up as for EuropeWin_DrawEuropeShips; then the title as for
 * EuropeWin_DrawTitle, from the title's numbers and more numbers given in place of the
 * case's; then the market as for EuropeWin_DrawMarket, from the four numbers given for it;
 * and the unit picked on the docks. The power shown is the title's. Calls are noted from
 * the one the case names on, as many as are noted. The port's bounds are the screen's.
 * answer's numbers: the title's bytes weighted by their places. */
struct europe_mode_case {
    struct europe_ships_case ships;
    i16 title_numbers[6];
    i16 title_more[10];
    i16 market[4];
    i16 docks_picked;
    i16 first_call_noted;
} __attribute__((packed));

extern void europe_change_mode(void);

static ColChild *set_up_the_title_given(const struct europe_mode_case *mode)
{
    i16 case_numbers[6];
    i16 case_more[10];
    ColChild *child;

    __builtin_memcpy(case_numbers, drawn.numbers, sizeof case_numbers);
    __builtin_memcpy(case_more, drawn.more, sizeof case_more);
    __builtin_memcpy(drawn.numbers, mode->title_numbers, sizeof case_numbers);
    __builtin_memcpy(drawn.more, mode->title_more, sizeof case_more);
    child = set_up_europe_title();
    __builtin_memcpy(drawn.numbers, case_numbers, sizeof case_numbers);
    __builtin_memcpy(drawn.more, case_more, sizeof case_more);
    return child;
}

/* Reads and sets up europe_change_mode's case, and answers the title bar's child. */
static ColChild *put_europe_mode_case(struct europe_mode_case *mode_given)
{
    struct europe_mode_case mode;
    i16 *shown_nation = (i16 *)(drawn_window + PORT_SIZEOF_COLCHILD);
    int nation;
    ColChild *child;
    int goods;

    read_exactly(&mode, sizeof mode);
    *mode_given = mode;
    nation = mode.title_numbers[5];
    EuropeWin_UpdateEurope((void *)drawn_window, 0, 0, 0, 0);
    last_copied_from->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    SetRect(&((GRPort *)drawn_window)->bounds, 0, 0, 640, 480);
    child = set_up_the_title_given(&mode);
    put_europe_ships_case(&mode.ships);
    *shown_nation = (i16)nation;
    for (goods = 0; goods < GOODS_KINDS; goods++) {
        g_nations[nation].price[goods] = (signed char)(mode.market[0] + goods * mode.market[1]);
        g_goods[goods].spread = (signed char)(mode.market[2] + goods);
    }
    g_nations[nation].boycott = mode.market[3];
    g_land_unit_index = mode.docks_picked;
    return child;
}

/* Notes the calls from the case's first call compared on, while the routine runs on the
 * game's Europe window. */
static void run_noting_a_stretch_on_europe(int first_call, void (*routine)(void))
{
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    noting_a_stretch = 1;
    first_call_noted = first_call;
    calls_passed_over = 0;
    run_on_a_game_window(europe_screen_object, sizeof europe_screen_object, routine);
    noting_a_stretch = 0;
}

static void draw_europe_change_mode(void)
{
    struct europe_mode_case mode;
    ColChild *child = put_europe_mode_case(&mode);

    run_noting_a_stretch_on_europe(mode.first_call_noted, europe_change_mode);
    drawn_result = weighted_title(child);
}
static void run_europe_change_mode_cases(void) { run_drawn_cases(draw_europe_change_mode); }

/* EuropeWin_DrawEurope
 * As europe_change_mode's case, the routine given the Europe screen's own window.
 * answer's numbers: the title's bytes weighted by their places, then the ships in port
 * counted in the low byte and the damaged ones among them in the high byte. */
extern void EuropeWin_DrawEurope(void *w);

static void draw_the_europe_screen_window(void)
{
    EuropeWin_DrawEurope(europe_screen_object);
}

static void draw_EuropeWin_DrawEurope(void)
{
    struct europe_mode_case mode;
    ColChild *child = put_europe_mode_case(&mode);

    run_noting_a_stretch_on_europe(mode.first_call_noted, draw_the_europe_screen_window);
    drawn_result = weighted_title(child);
    second_drawn_result = (i16)((g_ships_in_port & 0xff) | (g_damaged_in_port << 8));
}
static void run_EuropeWin_DrawEurope_cases(void) { run_drawn_cases(draw_EuropeWin_DrawEurope); }

/* draw_europe_screen: as EuropeWin_DrawEurope, the game's Europe screen being the one drawn. */
extern void draw_europe_screen(void);

static void draw_draw_europe_screen(void)
{
    struct europe_mode_case mode;
    ColChild *child = put_europe_mode_case(&mode);

    run_noting_a_stretch_on_europe(mode.first_call_noted, draw_europe_screen);
    drawn_result = weighted_title(child);
    second_drawn_result = (i16)((g_ships_in_port & 0xff) | (g_damaged_in_port << 8));
}
static void run_draw_europe_screen_cases(void) { run_drawn_cases(draw_draw_europe_screen); }

/* EuropeWin_EuropeKeyParse and EuropeWin_MotherFuckinAsciiParse, the latter given the
 * key's low byte.
 * As europe_change_mode's case, the current power being the one the screen shows, as
 * set_nation makes it; then the
 * key; whether the Europe screen's modal loop is active; the game's flags; whether the
 * screen's own loop runs; whether the screen is the window whose event is handled (16-bit
 * each); and the modal window (32-bit).
 * answer: the modal window afterwards (32-bit); then the title, weighted by place, and
 * whether the screen's loop runs. */
struct europe_key_case {
    i16 key;
    i16 modal_active;
    i16 game_flags;
    i16 running;
    i16 is_event_handled;
    far_ref modal_window;
} __attribute__((packed));

extern void EuropeWin_EuropeKeyParse(int key);
extern void EuropeWin_MotherFuckinAsciiParse(unsigned char key);

static int key_parsed;
static void parse_the_key(void) { EuropeWin_EuropeKeyParse(key_parsed); }
static void parse_the_letter(void) { EuropeWin_MotherFuckinAsciiParse((unsigned char)key_parsed); }

static void draw_a_europe_key(void (*parse)(void))
{
    struct europe_mode_case mode;
    struct europe_key_case key;
    ColChild *child = put_europe_mode_case(&mode);
    EventWin *screen_events = (EventWin *)(drawn_window + PORT_DIALOG_BASE);
    far_ref modal_window_after;

    if (!read_exactly(&key, sizeof key))
        exit(1);
    g_cur_nation = mode.title_numbers[5];
    g_cur_nation_rec = &g_nations[g_cur_nation];
    key_parsed = key.key;
    g_modal_active = key.modal_active;
    g_game.game_flags = key.game_flags;
    screen_events->running = key.running;
    g_current_window = key.is_event_handled
                           ? (EventWin *)(europe_screen_object + PORT_DIALOG_BASE)
                           : 0;
    g_modal_win = (EventWin *)key.modal_window;
    run_noting_a_stretch_on_europe(mode.first_call_noted, parse);
    modal_window_after = (far_ref)g_modal_win;
    write_exactly(&modal_window_after, sizeof modal_window_after);
    drawn_result = weighted_title(child);
    second_drawn_result = screen_events->running;
}
static void draw_EuropeWin_EuropeKeyParse(void) { draw_a_europe_key(parse_the_key); }
static void run_EuropeWin_EuropeKeyParse_cases(void)
{
    run_drawn_cases(draw_EuropeWin_EuropeKeyParse);
}
static void draw_EuropeWin_MotherFuckinAsciiParse(void) { draw_a_europe_key(parse_the_letter); }
static void run_EuropeWin_MotherFuckinAsciiParse_cases(void)
{
    run_drawn_cases(draw_EuropeWin_MotherFuckinAsciiParse);
}

/* ColonyWin_DrawColonyUnits
 * Units 0 and 1 are set up as for PieceDraw, misc words are numbered as
 * number_the_misc_words does, and each kind of unit is named by the stored text of its
 * number. Then come: the colony the screen shows; the column | row<<8 of its square; the
 * units there are; which of the units that carry no cargo is picked; whether a scout is
 * visiting; how many more units stand below units 0 and 1, each a copy of one of them and
 * with all of them stacked one below the other (none leaves the two as PieceDraw stacks
 * them); the item the colony builds and the stored text that names it; the stored text of
 * the line written while no scout visits (16-bit each); and the holds of each kind of unit.
 * answer's numbers: the colony the game was last asked for, and the record that is current. */
struct colony_units_case {
    i16 colony;
    i16 square;
    i16 unit_count;
    i16 picked;
    i16 scout_visit;
    i16 fleet;
    i16 item;
    i16 item_name;
    i16 square_label;
    unsigned char kind_holds[UNIT_KINDS];
} __attribute__((packed));

#define COLONY_MISC_SQUARE_LABEL 1

extern void ColonyWin_DrawColonyUnits(void *window);

static void name_the_item(int item, i16 name)
{
    if (item >= 0 && item < BUILDING_KINDS)
        g_buildings[item].name = name;
    else if (item >= BUILDING_KINDS && item < BUILDING_KINDS + BUILDABLE_UNIT_KINDS)
        g_unit_types[item - BUILDING_KINDS + FIRST_BUILDABLE_UNIT_KIND].name = name;
    else
        g_misc_words[MISC_NOTHING] = name;
}

static void draw_ColonyWin_DrawColonyUnits(void)
{
    struct colony_units_case units;
    int number_place = colony_number_place();
    int kind;

    read_exactly(&units, sizeof units);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    put_piece_case();
    *(i16 *)(drawn_window + number_place) = units.colony;
    g_map_size.w = 0;
    g_map_size.h = 0;
    number_the_misc_words();
    for (kind = 0; kind < UNIT_KINDS; kind++) {
        g_unit_types[kind].name = (i16)kind;
        g_unit_types[kind].holds = units.kind_holds[kind];
    }
    if (units.fleet != 0)
        stack_a_column_of_copies(2 + units.fleet);
    g_game.colony_count = units.colony + 1;
    __builtin_memset(&g_colonies[units.colony], 0, sizeof g_colonies[0]);
    g_colonies[units.colony].x = (unsigned char)low_byte(units.square);
    g_colonies[units.colony].y = (unsigned char)high_byte(units.square);
    g_colonies[units.colony].item = (signed char)units.item;
    name_the_item((signed char)units.item, units.item_name);
    g_cmisc_word[COLONY_MISC_SQUARE_LABEL] = units.square_label;
    g_game.unit_count = units.unit_count;
    g_tile_sel = units.picked;
    g_scout_visit = units.scout_visit;
    ColonyWin_DrawColonyUnits((void *)drawn_window);
    drawn_result = (i16)g_cur_colony_idx;
    second_drawn_result = (i16)(g_cur_colony_rec - g_colonies);
}
static void run_ColonyWin_DrawColonyUnits_cases(void)
{
    run_drawn_cases(draw_ColonyWin_DrawColonyUnits);
}

__attribute__((weak)) unsigned char g_show_icon_counts;

#define TALLIED_GOODS 20
#define LUMBER 5
#define HAMMERS 16
#define LABELS_BEFORE_DRAWING 7

/* Where the colony screen keeps its colony's number is found by having it close once.
 * numbers: the colony the screen shows; what the game holds for whether counts are
 *          written over stacks; a bit for each of the sixteen kinds of goods that is
 *          made; how much lumber is cut; a bit for each kind of goods that goes short,
 *          the kinds past the sixteenth sharing the bits of the first; how many colonies
 *          there are.
 * more: how much of the first kind of goods is made and how much more of each next kind;
 *       the same two for what comes out of the stock, and for what goes short; the kind
 *       of goods the first kind is made from and how much higher each next kind's is; how
 *       much lumber is used; how many hammers are made.
 * answer's numbers: the colony the game was last asked for, and whether counts are
 *                   written afterwards. */
static void draw_ColonyWin_DrawMakeList(void)
{
    static char window_before[SCREEN_OBJECT_BYTES];
    int number_place = 0;
    int goods;

    __builtin_memcpy(window_before, drawn_window, sizeof drawn_window);
    ColonyWin_Done((void *)drawn_window);
    while (number_place < SCREEN_OBJECT_BYTES - 2
           && drawn_window[number_place] == window_before[number_place])
        number_place++;
    __builtin_memcpy(drawn_window, window_before, sizeof drawn_window);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    *(i16 *)(drawn_window + number_place) = drawn.numbers[0];

    g_game.colony_count = drawn.numbers[5];
    __builtin_memset(g_colonies, 0, sizeof g_colonies[0] * 8);
    g_show_icon_counts = (unsigned char)drawn.numbers[1];
    g_draw_labels = LABELS_BEFORE_DRAWING;
    for (goods = 0; goods < TALLIED_GOODS; goods++) {
        g_prod[goods] = goods < 16 && (drawn.numbers[2] >> goods & 1)
                            ? (i16)(drawn.more[0] + goods * drawn.more[1]) : 0;
        g_deficit[goods] = (i16)(drawn.more[2] + goods * drawn.more[3]);
        g_shortfall[goods] = drawn.numbers[4] >> (goods & 15) & 1
                                 ? (i16)(drawn.more[4] + goods * drawn.more[5]) : 0;
        g_goods_input[goods] = (signed char)(drawn.more[6] + goods * drawn.more[7]);
        g_consumption[goods] = 0;
    }
    g_prod[LUMBER] = drawn.numbers[3];
    g_consumption[LUMBER] = drawn.more[8];
    g_prod[HAMMERS] = drawn.more[9];
    ColonyWin_DrawMakeList((void *)drawn_window);
    drawn_result = (i16)g_cur_colony_idx;
    second_drawn_result = (i16)g_draw_labels;
}
static void run_ColonyWin_DrawMakeList_cases(void) { run_drawn_cases(draw_ColonyWin_DrawMakeList); }

/* ColonyWin_DrawMiscellaneous
 * The colony screen names its colony as for ColonyWin_DrawColonists, and shows its picture
 * as there. Where it keeps the handles of its buttons to buy and to change what is built is
 * found once: the second's by ColonyWin_TimerProc hiding it in a screen whose every 16-bit
 * place holds its own number, the first's by the panel hiding it with the BUTTON_SEARCH
 * places before the second's so numbered; the oracle stops if it is not among them. Every
 * kind of goods the colony tallies is made, in steps; it builds the case's item with the
 * case's hammers put in, and has no units on its square.
 * numbers: the colony; the colony mode; whether the panel is shown at once; the handles of
 *          the buttons to buy and to change what is built; how many colonies there are
 * more: how much of the first kind of goods is made and how much more of each next kind;
 *       what the colony builds and the hammers put in
 * answer's numbers: the colony the game was last asked for, and the record that is
 * current. */
#define BUTTON_SEARCH 64
#define SHOWS_WHAT_IS_MADE 0

__attribute__((weak)) unsigned char g_colony_mode;

extern void ColonyWin_DrawMiscellaneous(void *window, int redraw);

static int building_button_places[2];

static void find_the_building_buttons(int number_place)
{
    static i16 screen_places[SCREEN_OBJECT_BYTES / 2];
    static char window_before[SCREEN_OBJECT_BYTES];
    i16 *window_places = (i16 *)drawn_window;
    int place;
    int call;

    for (place = 0; place < SCREEN_OBJECT_BYTES / 2; place++)
        screen_places[place] = place;
    g_colony_window_ptr = screen_places;
    g_colony_ctl_visible = 1;
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    ColonyWin_TimerProc();
    building_button_places[1] = noted[0].numbers[0];

    __builtin_memcpy(window_before, drawn_window, sizeof drawn_window);
    *(i16 *)(drawn_window + number_place) = 0;
    for (place = building_button_places[1] - BUTTON_SEARCH; place < building_button_places[1];
         place++)
        window_places[place] = place;
    g_colony_mode = SHOWS_WHAT_IS_MADE;
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    ColonyWin_DrawMiscellaneous((void *)drawn_window, 0);
    __builtin_memcpy(drawn_window, window_before, sizeof drawn_window);
    for (call = 0; call < calls_made && noted[call].call != HIDE_CONTROL; call++)
        ;
    building_button_places[0] = noted[call].numbers[0];
    if (call == calls_made
        || building_button_places[0] < building_button_places[1] - BUTTON_SEARCH
        || building_button_places[0] >= building_button_places[1])
        exit(1);
}

static void draw_ColonyWin_DrawMiscellaneous(void)
{
    Colony *colony = &g_colonies[drawn.numbers[0]];
    int number_place = colony_number_place();
    int goods;

    if (building_button_places[1] == 0)
        find_the_building_buttons(number_place);
    ColonyWin_UpdateColony((void *)drawn_window, 0, 0, 0, 0);
    last_copied_from->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    *(i16 *)(drawn_window + number_place) = drawn.numbers[0];
    ((i16 *)drawn_window)[building_button_places[0]] = drawn.numbers[3];
    ((i16 *)drawn_window)[building_button_places[1]] = drawn.numbers[4];

    g_game.colony_count = drawn.numbers[5];
    g_game.unit_count = 0;
    __builtin_memset(&g_colonies[0], 0, sizeof g_colonies[0]);
    __builtin_memset(colony, 0, sizeof *colony);
    colony->item = (signed char)drawn.more[2];
    colony->hammers = drawn.more[3];
    for (goods = 0; goods < TALLIED_GOODS; goods++) {
        g_prod[goods] = (i16)(drawn.more[0] + goods * drawn.more[1]);
        g_deficit[goods] = 0;
        g_shortfall[goods] = 0;
        g_goods_input[goods] = 0;
        g_consumption[goods] = 0;
    }
    g_colony_mode = (unsigned char)drawn.numbers[1];
    ColonyWin_DrawMiscellaneous((void *)drawn_window, drawn.numbers[2]);
    drawn_result = (i16)g_cur_colony_idx;
    second_drawn_result = (i16)(g_cur_colony_rec - g_colonies);
}
static void run_ColonyWin_DrawMiscellaneous_cases(void)
{
    run_drawn_cases(draw_ColonyWin_DrawMiscellaneous);
}


/* Noted for the port's surface, with the area outlined. */
__attribute__((weak)) void GRPort_DrawRect(GRPort *port, RECT *area)
{
    note_area(note_call(DRAW_RECT, port->win), area);
}

__attribute__((weak)) void GRPort_SetClip(GRPort *port, RECT *area)
{
    note_area(note_call(SET_CLIP, port->win), area);
}

__attribute__((weak)) void GRPort_ResetClip(GRPort *port)
{
    note_call(RESET_CLIP, port->win);
}

#define CUSTOMIZE_CHOICES 4

/* The dialog's boxes follow the part of it every game window has, then four numbers, the
 * box chosen in each family, two buttons, the port of its picture, two numbers and the
 * family the mouse is choosing in. Box b is the case's inside moved 3 b across and 5 b
 * down. The dialog's own port has bounds from 1, 2 to its width, 99.
 * numbers: the box chosen in each of the four families; the family the mouse is choosing
 *          in. */
static void draw_Customize_DrawIt_set_up(void)
{
    GRPort *port = (GRPort *)drawn_window;
    RECT *boxes = (RECT *)(drawn_window + PORT_SIZEOF_GAMEWIN);
    i16 *chosen = (i16 *)(boxes + CUSTOMIZE_BOXES) + 4;
    GRPort *picture = (GRPort *)((char *)(chosen + CUSTOMIZE_CHOICES) + 2 * PORT_SIZEOF_SBUTTON);
    i16 *family = (i16 *)((char *)picture + PORT_SIZEOF_GRPORT) + 2;
    int number;

    for (number = 0; number < CUSTOMIZE_BOXES; number++) {
        boxes[number].left = drawn.inside[0] + 3 * number;
        boxes[number].top = drawn.inside[1] + 5 * number;
        boxes[number].right = drawn.inside[2] + 3 * number;
        boxes[number].bottom = drawn.inside[3] + 5 * number;
    }
    for (number = 0; number < CUSTOMIZE_CHOICES; number++)
        chosen[number] = drawn.numbers[number];
    *family = drawn.numbers[4];
    picture->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    port->bounds.left = 1;
    port->bounds.top = 2;
    port->bounds.right = drawn.port_width;
    port->bounds.bottom = 99;
}

static void draw_Customize_DrawIt(void)
{
    draw_Customize_DrawIt_set_up();
    Customize_DrawIt((void *)drawn_window);
}
static void run_Customize_DrawIt_cases(void) { run_drawn_cases(draw_Customize_DrawIt); }

/* numbers: how tall the window's port is; how wide the desktop is. */
static void draw_ColChild_Center(void)
{
    ((GRPort *)drawn_window)->h = drawn.numbers[0];
    give_desktop_of_width(drawn.numbers[1]);
    ColChild_Center((void *)drawn_window);
}
static void run_ColChild_Center_cases(void) { run_drawn_cases(draw_ColChild_Center); }


/* Noted for the port's surface, with the area and the depth and the two colours. */
__attribute__((weak)) void FrameInfoRect(GRPort *port, RECT *area, int depth, int light,
                                         int dark)
{
    struct noted_call *note = note_call(FRAME_INFO_RECT, port->win);

    note_area(note, area);
    note->numbers[0] = depth;
    note->numbers[1] = light;
    note->numbers[2] = dark;
}

/* A dialog that asks for one choice keeps, after the part of it every game window has, its
 * boxes, a number, the choice, two buttons and the port of its picture. Box b is the
 * case's inside moved 3 b across and 5 b down. The dialog's own port has bounds from 1, 2
 * to its width, 99. */
static void set_up_choice_dialog(int box_count, int choice)
{
    GRPort *port = (GRPort *)drawn_window;
    RECT *boxes = (RECT *)(drawn_window + PORT_SIZEOF_GAMEWIN);
    i16 *chosen = (i16 *)(boxes + box_count) + 1;
    GRPort *picture = (GRPort *)((char *)(chosen + 1) + 2 * PORT_SIZEOF_SBUTTON);
    int number;

    for (number = 0; number < box_count; number++) {
        boxes[number].left = drawn.inside[0] + 3 * number;
        boxes[number].top = drawn.inside[1] + 5 * number;
        boxes[number].right = drawn.inside[2] + 3 * number;
        boxes[number].bottom = drawn.inside[3] + 5 * number;
    }
    *chosen = choice;
    picture->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    port->bounds.left = 1;
    port->bounds.top = 2;
    port->bounds.right = drawn.port_width;
    port->bounds.bottom = 99;
}

#define DIFFICULTY_LEVELS 5

/* Level l is named by stored text l + numbers[1], and what it means is said by stored
 * text l + numbers[2].
 * numbers: the level chosen, from one; the two stored texts of the first level. */
static void draw_SetDifficulty_DrawIt(void)
{
    int level;

    set_up_choice_dialog(DIFFICULTY_LEVELS, drawn.numbers[0]);
    for (level = 0; level < DIFFICULTY_LEVELS; level++) {
        g_difficulty_words[level] = (i16)(drawn.numbers[1] + level);
        g_misc_words[MISC_EASIEST + level] = (i16)(drawn.numbers[2] + level);
    }
    SetDifficulty_DrawIt((void *)drawn_window);
}
static void run_SetDifficulty_DrawIt_cases(void) { run_drawn_cases(draw_SetDifficulty_DrawIt); }

/* Power p is named by stored text p + numbers[1], what choosing it means is said by stored
 * text p + numbers[2], and its colour is p + numbers[3].
 * numbers: the power chosen, from one; the two stored texts and the colour of the first. */
static void draw_SetNations_DrawIt(void)
{
    int power;

    set_up_choice_dialog(EUROPEAN_NATION_COUNT, drawn.numbers[0]);
    for (power = 0; power < EUROPEAN_NATION_COUNT; power++) {
        g_nation_name[power] = (i16)(drawn.numbers[1] + power);
        g_misc_words[MISC_IMMIGRATION + power] = (i16)(drawn.numbers[2] + power);
        g_nation_colour[power] = (unsigned char)(drawn.numbers[3] + power);
    }
    SetNations_DrawIt((void *)drawn_window);
}
static void run_SetNations_DrawIt_cases(void) { run_drawn_cases(draw_SetNations_DrawIt); }

/* The button is held for more[first] looks at the mouse, which find it at more[first + 1],
 * more[first + 2], then the next two and so on. */
static void hold_the_button_from(int first)
{
    mouse_looks_left = drawn.more[first];
    mouse_script = &drawn.more[first + 1];
}

/* drag_sprite: the window's port is numbers[0] wide and numbers[1] tall, the picture's
 * bounds start at numbers[4] across, and the drag starts at numbers[2], numbers[3]. The
 * button is held from more[0]. Answers where the mouse was let go. */
__attribute__((weak)) void UnionRect(RECT *united, RECT *first, RECT *second)
{
    int first_empty = first->left >= first->right || first->top >= first->bottom;
    int second_empty = second->left >= second->right || second->top >= second->bottom;
    RECT both;

    if (first_empty || second_empty) {
        static const RECT nothing;
        *united = first_empty ? (second_empty ? nothing : *second) : *first;
        return;
    }
    both.left = first->left < second->left ? first->left : second->left;
    both.top = first->top < second->top ? first->top : second->top;
    both.right = first->right > second->right ? first->right : second->right;
    both.bottom = first->bottom > second->bottom ? first->bottom : second->bottom;
    *united = both;
}

static void draw_drag_sprite(void)
{
    GRPort *port = (GRPort *)drawn_window;
    Sprite picture;
    int let_go_x, let_go_y;

    port->w = drawn.numbers[0];
    port->h = drawn.numbers[1];
    __builtin_memset(&picture, 0, sizeof picture);
    picture.bounds.left = drawn.numbers[4];
    hold_the_button_from(0);
    drag_sprite(drawn_window, &picture, drawn.numbers[2], drawn.numbers[3], &let_go_x,
                &let_go_y);
    mouse_script = 0;
    drawn_result = (i16)let_go_x;
    second_drawn_result = (i16)let_go_y;
}
static void run_drag_sprite_cases(void) { run_drawn_cases(draw_drag_sprite); }

/* The dialog is the window whose event is being handled while a click is, if `is_it`. */
static void click_as_the_event_window(int is_it, void (*click)(int, int))
{
    void *before = g_current_window;

    g_current_window = is_it ? drawn_window + PORT_DIALOG_BASE : 0;
    hold_the_button_from(2);
    click(drawn.more[0], drawn.more[1]);
    g_current_window = before;
}

/* dispatch_click: the window's port is numbers[0] wide and numbers[1] tall. The click is at
 * more[0], more[1] on the window whose event is being handled, and the button is held
 * from more[2]. */
extern void dispatch_click(int x, int y);

static void draw_dispatch_click(void)
{
    GRPort *port = (GRPort *)drawn_window;

    port->w = drawn.numbers[0];
    port->h = drawn.numbers[1];
    click_as_the_event_window(1, dispatch_click);
    mouse_script = 0;
}
static void run_dispatch_click_cases(void) { run_drawn_cases(draw_dispatch_click); }

/* As SetDifficulty_DrawIt's, with the box the mouse was last over before the press as
 * numbers[1]. A press is on box more[0], from one, and the button is held from more[1];
 * a click is at more[0], more[1], the dialog is the window whose event is being handled
 * if numbers[2] is not nought, and the button is held from more[2]. Answers the box the
 * mouse was last over and the choice. */
static void press_a_choice_of_one(int box_count, void (*press)(void))
{
    i16 *last_over = (i16 *)((RECT *)(drawn_window + PORT_SIZEOF_GAMEWIN) + box_count);

    set_up_choice_dialog(box_count, drawn.numbers[0]);
    *last_over = drawn.numbers[1];
    press();
    mouse_script = 0;
    drawn_result = last_over[0];
    second_drawn_result = last_over[1];
}

/* The first level's stored texts are 26 and 40. */
static void give_the_levels_their_texts(void)
{
    int level;

    for (level = 0; level < DIFFICULTY_LEVELS; level++) {
        g_difficulty_words[level] = (i16)(26 + level);
        g_misc_words[MISC_EASIEST + level] = (i16)(40 + level);
    }
}

static void press_SetDifficulty(void)
{
    hold_the_button_from(1);
    SetDifficulty_DoMessage((void *)drawn_window, drawn.more[0]);
}
static void draw_SetDifficulty_DoMessage(void)
{
    give_the_levels_their_texts();
    press_a_choice_of_one(DIFFICULTY_LEVELS, press_SetDifficulty);
}
static void run_SetDifficulty_DoMessage_cases(void)
{
    run_drawn_cases(draw_SetDifficulty_DoMessage);
}

static void click_SetDifficulty(void)
{
    click_as_the_event_window(drawn.numbers[2], SetDifficulty_LeftMouseClick);
}
static void draw_SetDifficulty_LeftMouseClick(void)
{
    give_the_levels_their_texts();
    press_a_choice_of_one(DIFFICULTY_LEVELS, click_SetDifficulty);
}
static void run_SetDifficulty_LeftMouseClick_cases(void)
{
    run_drawn_cases(draw_SetDifficulty_LeftMouseClick);
}

/* The first power's stored texts are 26 and 40, and its colour 0x11. */
static void give_the_powers_their_texts(void)
{
    int power;

    for (power = 0; power < EUROPEAN_NATION_COUNT; power++) {
        g_nation_name[power] = (i16)(26 + power);
        g_misc_words[MISC_IMMIGRATION + power] = (i16)(40 + power);
        g_nation_colour[power] = (unsigned char)(0x11 + power);
    }
}

static void press_SetNations(void)
{
    hold_the_button_from(1);
    SetNations_DoMessage((void *)drawn_window, drawn.more[0]);
}
static void draw_SetNations_DoMessage(void)
{
    give_the_powers_their_texts();
    press_a_choice_of_one(EUROPEAN_NATION_COUNT, press_SetNations);
}
static void run_SetNations_DoMessage_cases(void) { run_drawn_cases(draw_SetNations_DoMessage); }

static void click_SetNations(void)
{
    click_as_the_event_window(drawn.numbers[2], SetNations_LeftMouseClick);
}
static void draw_SetNations_LeftMouseClick(void)
{
    give_the_powers_their_texts();
    press_a_choice_of_one(EUROPEAN_NATION_COUNT, click_SetNations);
}
static void run_SetNations_LeftMouseClick_cases(void)
{
    run_drawn_cases(draw_SetNations_LeftMouseClick);
}

/* As Customize_DrawIt's, with the box the mouse was last over in every family before the
 * press as numbers[5]; a press or a click as for the dialogs that ask for one choice, with
 * the dialog always the window whose event is being handled. Writes, before what was
 * drawn, the box the mouse was last over and the box chosen in each family, and the
 * family chosen in. */
static void press_customize(void (*press)(void))
{
    i16 *last_over = (i16 *)((RECT *)(drawn_window + PORT_SIZEOF_GAMEWIN) + CUSTOMIZE_BOXES);
    GRPort *picture =
        (GRPort *)((char *)(last_over + 2 * CUSTOMIZE_CHOICES) + 2 * PORT_SIZEOF_SBUTTON);
    i16 *family = (i16 *)((char *)picture + PORT_SIZEOF_GRPORT) + 2;
    int number;

    draw_Customize_DrawIt_set_up();
    for (number = 0; number < CUSTOMIZE_CHOICES; number++)
        last_over[number] = drawn.numbers[5];
    press();
    mouse_script = 0;
    for (number = 0; number < 2 * CUSTOMIZE_CHOICES; number++)
        write_i16(last_over[number]);
    write_i16(*family);
}

static void press_Customize(void)
{
    hold_the_button_from(1);
    Customize_DoMessage((void *)drawn_window, drawn.more[0]);
}
static void draw_Customize_DoMessage(void) { press_customize(press_Customize); }
static void run_Customize_DoMessage_cases(void) { run_drawn_cases(draw_Customize_DoMessage); }

static void click_Customize(void) { click_as_the_event_window(1, Customize_LeftMouseClick); }
static void draw_Customize_LeftMouseClick(void) { press_customize(click_Customize); }
static void run_Customize_LeftMouseClick_cases(void)
{
    run_drawn_cases(draw_Customize_LeftMouseClick);
}

/* SetNations_Init, SetDifficulty_Init, Customize_Init
 * The dialog is the runner's own object, at INITIALISED_SCREEN_AT, every byte of it
 * UNTOUCHED_BYTE before its class makes it, and its drawing port's surface
 * GAME_WINDOW_SURFACE afterwards. The texts, the fonts,
 * the colour drawn with and the width of a letter are those of the plain drawn case, and
 * the powers' and the levels' texts those of their DoMessage runners; pictures are as large
 * as the screen. The system leaves the dialog's drawing port as it is, so the case gives
 * its size. Each task handled is noted with which handler (CHOICE_HANDLER_*) the
 * dialog's left button going down, its accept button and its cancel button call, as the
 * three numbers; after as many tasks as the system answers, the dialog is the window whose
 * event is being handled while its accept button's action is called with the button given.
 * case:   whether a backdrop is open (one byte); the main window's and the backdrop's
 *         windows (32-bit each); the game's four options for the New World and the button
 *         clicked, the width and the height of the dialog's drawing port (16-bit each); what
 *         the system answers (32-bit)
 * answer: what the routine gives and the four options afterwards (16-bit each); the boxes;
 *         the numbers
 *         the dialog keeps between its boxes and its buttons, and after its picture's port
 *         (16-bit each); for each button, its control's kind, id, area, handle, whether it
 *         takes the keyboard first, its key and where the key is in its title, whether its
 *         window is the dialog's part, where its next control is (CHOICE_CONTROL_*), and
 *         whether it is enabled (16-bit each); where the dialog's first control is
 *         (16-bit); how many calls were made on the system (one byte) and the calls */
#define CHOICE_HANDLER_NONE 0
#define CHOICE_HANDLER_OTHER -1
#define CHOICE_CONTROL_NONE 0
#define CHOICE_CONTROL_ACCEPT 1
#define CHOICE_CONTROL_CANCEL 2
#define CHOICE_CONTROL_OTHER 3
#define CHOICE_DIALOG_BYTES (PORT_SIZEOF_GAMEWIN + CUSTOMIZE_BOXES * (int)sizeof(RECT)         \
                             + 2 * CUSTOMIZE_CHOICES * 2 + 2 * PORT_SIZEOF_SBUTTON             \
                             + PORT_SIZEOF_GRPORT + 3 * 2)

extern int SetNations_Init(void *dialog);
extern int SetDifficulty_Init(void *dialog);
extern int Customize_Init(void *dialog);
extern void SetNations_OkButtonClick(int button);
extern void SetDifficulty_OkButtonClick(int button);
extern void Customize_OkButtonClick(int button);
extern void make_difficulty_window(void *window) __asm__("_ZN13SetDifficultyC1Ev");
extern void make_nations_window(void *window) __asm__("_ZN10SetNationsC1Ev");
extern void make_customize_window(void *window) __asm__("_ZN9CustomizeC1Ev");

struct choice_button {
    i16 kind;
    i16 id;
    void *win;
    RECT rect;
    i16 hwnd;
    void *next;
    signed char initial_focus;
    signed char hotkey;
    i16 hotkey_pos;
    i16 enabled;
    void (*action)(int button);
    i16 colour;
} __attribute__((packed));

static char choice_dialog[CHOICE_DIALOG_BYTES];
static int tasks_handled;
/* How far into the dialog its accept button is; its cancel button follows. */
static int choice_accept_offset;

/* The dialog the routine shows: the runner's own, or the one it adopted from the routine's
 * stack. */
static char *choice_dialog_in_use(void)
{
    if (adopting_a_stack_window)
        return (char *)adopted_dialog_part - PORT_DIALOG_BASE;
    return choice_dialog;
}

static struct choice_button *choice_accept(void)
{
    return (struct choice_button *)(choice_dialog_in_use() + choice_accept_offset);
}

static struct choice_button *choice_cancel(void) { return choice_accept() + 1; }

static i16 choice_handler_number(void *handler)
{
    static void *const handlers[] = {
        (void *)SetNations_LeftMouseClick,    (void *)SetNations_OkButtonClick,
        (void *)SetDifficulty_LeftMouseClick, (void *)SetDifficulty_OkButtonClick,
        (void *)Customize_LeftMouseClick,     (void *)Customize_OkButtonClick,
    };
    int number;

    if (handler == 0)
        return CHOICE_HANDLER_NONE;
    for (number = 0; number < (int)(sizeof handlers / sizeof handlers[0]); number++)
        if (handlers[number] == handler)
            return (i16)(number + 1);
    return CHOICE_HANDLER_OTHER;
}

static i16 choice_control_number(void *control)
{
    if (control == 0)
        return CHOICE_CONTROL_NONE;
    if (control == choice_accept())
        return CHOICE_CONTROL_ACCEPT;
    if (control == choice_cancel())
        return CHOICE_CONTROL_CANCEL;
    return CHOICE_CONTROL_OTHER;
}

static i16 choice_button_given;

static void click_a_choice_button_after_the_tasks_asked(struct noted_call *note)
{
    char *dialog_part = choice_dialog_in_use() + PORT_DIALOG_BASE;
    EventTable *table = (EventTable *)(dialog_part + PORT_SCREEN_DSIZE);

    note->numbers[0] = choice_handler_number(table->on_lbutton_down);
    note->numbers[1] = choice_handler_number((void *)choice_accept()->action);
    note->numbers[2] = choice_handler_number((void *)choice_cancel()->action);
    if (++tasks_handled == (int)given.system_answer) {
        void *handled_before = g_current_window;

        g_current_window = dialog_part;
        choice_accept()->action(choice_button_given);
        g_current_window = handled_before;
    }
}

static void write_choice_button(struct choice_button *button)
{
    write_i16(button->kind);
    write_i16(button->id);
    write_area(&button->rect);
    write_i16(button->hwnd);
    write_i16(button->initial_focus);
    write_i16(button->hotkey);
    write_i16(button->hotkey_pos);
    write_i16(button->win == choice_dialog_in_use() + PORT_DIALOG_BASE);
    write_i16(choice_control_number(button->next));
    write_i16(button->enabled);
}

struct choice_case {
    signed char has_backdrop;
    far_ref main_window;
    far_ref backdrop_window;
    i16 options[CUSTOMIZE_CHOICES];
    i16 button;
} __attribute__((packed));

static EventWin choice_backdrop;

static void begin_choice_runs(int accept_offset)
{
    choice_accept_offset = accept_offset;
    store_two_letter_texts();
    give_the_powers_their_texts();
    give_the_levels_their_texts();
    g_font_small.hfont = 0x71;
    g_font_small.height = 9;
    g_heading_font.hfont = 0x72;
    g_heading_font.height = 9;
    g_draw_color = 0xa3;
    width_of_a_letter = 5;
    copy_to_port_listener = note_copy_to_port;
    do_task_listener = click_a_choice_button_after_the_tasks_asked;
    init_button_listener = note_button_made;
    focus_object = choice_dialog_in_use;
}

static void begin_choice_case(const struct choice_case *choice_given, u32 answer)
{
    int number;

    tasks_handled = 0;
    fill_with_pattern(&g_main_win, sizeof g_main_win, 47);
    ((Screen *)&g_main_win)->win = (void *)choice_given->main_window;
    fill_with_pattern(&choice_backdrop, sizeof choice_backdrop, 48);
    ((Screen *)&choice_backdrop)->win = (void *)choice_given->backdrop_window;
    g_backdrop_win = choice_given->has_backdrop ? &choice_backdrop : 0;
    for (number = 0; number < CUSTOMIZE_CHOICES; number++)
        g_world_opt[number] = choice_given->options[number];
    choice_button_given = choice_given->button;
    __builtin_memset(&given, 0, sizeof given);
    given.system_answer = answer;
    picture_given.width = 640;
    picture_given.height = 480;
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
}

static void write_world_options(void)
{
    int number;

    for (number = 0; number < CUSTOMIZE_CHOICES; number++)
        write_i16((i16)g_world_opt[number]);
}

static void end_choice_runs(void)
{
    do_task_listener = 0;
    init_button_listener = 0;
    focus_object = 0;
    copy_to_port_listener = 0;
    width_of_a_letter = 0;
    g_backdrop_win = 0;
}

/* The dialog, made by `make`, keeps `kept_numbers` numbers between its `box_count` boxes
 * and its buttons, and `last_numbers` after its picture's port. */
static void run_choice_dialog_cases(void (*make)(void *dialog), int (*init)(void *dialog),
                                    int box_count, int kept_numbers, int last_numbers)
{
    struct {
        struct choice_case choice;
        i16 port_size[2];
        u32 answer;
    } __attribute__((packed)) dialog_given;
    RECT *boxes = (RECT *)(choice_dialog + PORT_SIZEOF_GAMEWIN);
    char *kept = (char *)(boxes + box_count);
    char *last = kept + kept_numbers * 2 + 2 * PORT_SIZEOF_SBUTTON + PORT_SIZEOF_GRPORT;
    int number;

    begin_choice_runs((int)(kept - choice_dialog) + kept_numbers * 2);
    game_window_initialised = choice_dialog;
    object_initialised = choice_dialog + PORT_DIALOG_BASE;
    while (read_exactly(&dialog_given, sizeof dialog_given)) {
        __builtin_memset(choice_dialog, UNTOUCHED_BYTE, sizeof choice_dialog);
        make(choice_dialog);
        ((GRPort *)choice_dialog)->win = (void *)GAME_WINDOW_SURFACE;
        ((GRPort *)choice_dialog)->w = dialog_given.port_size[0];
        ((GRPort *)choice_dialog)->h = dialog_given.port_size[1];
        begin_choice_case(&dialog_given.choice, dialog_given.answer);
        write_i16((i16)init(choice_dialog));
        write_world_options();
        for (number = 0; number < box_count; number++)
            write_area(&boxes[number]);
        write_exactly(kept, kept_numbers * 2);
        write_exactly(last, last_numbers * 2);
        write_choice_button(choice_accept());
        write_choice_button(choice_cancel());
        write_i16(choice_control_number(
            ((DialogWin *)(choice_dialog + PORT_DIALOG_BASE))->first_ctl));
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    game_window_initialised = 0;
    object_initialised = &initialised_screen;
    end_choice_runs();
}
static void run_SetNations_Init_cases(void)
{
    run_choice_dialog_cases(make_nations_window, SetNations_Init, EUROPEAN_NATION_COUNT, 2, 2);
}
static void run_SetDifficulty_Init_cases(void)
{
    run_choice_dialog_cases(make_difficulty_window, SetDifficulty_Init, DIFFICULTY_LEVELS, 2, 2);
}
static void run_Customize_Init_cases(void)
{
    run_choice_dialog_cases(make_customize_window, Customize_Init, CUSTOMIZE_BOXES,
                            2 * CUSTOMIZE_CHOICES, 3);
}

/* set_nation, set_difficulty, customize
 * As for SetNations_Init's runner, but the dialog is the routine's own, which it keeps on
 * its stack and makes with its class there, and the runner adopts; its drawing port keeps
 * the size its class gives it.
 * case:   as for SetNations_Init's runner, less the size of the port; then the player's
 *         nation (16-bit), the level of difficulty (one byte) and what the system answers
 *         (32-bit)
 * answer: what the routine gives, the player's nation, the level of difficulty and the
 *         four options afterwards (16-bit each); how many calls were made on the system
 *         (one byte) and the calls */
extern int set_nation(void);
extern int set_difficulty(void);
extern int customize(void);

static void run_choice_wrapper_cases(int (*show)(void), int accept_offset)
{
    struct {
        struct choice_case choice;
        i16 nation;
        unsigned char difficulty;
        u32 answer;
    } __attribute__((packed)) wrapper_given;

    begin_choice_runs(accept_offset);
    adopting_a_stack_window = 1;
    while (read_exactly(&wrapper_given, sizeof wrapper_given)) {
        adopted_dialog_part = 0;
        begin_choice_case(&wrapper_given.choice, wrapper_given.answer);
        g_game.player_nation = wrapper_given.nation;
        g_game.difficulty = wrapper_given.difficulty;
        write_i16((i16)show());
        write_i16((i16)g_game.player_nation);
        write_i16(g_game.difficulty);
        write_world_options();
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    adopting_a_stack_window = 0;
    adopted_dialog_part = 0;
    end_choice_runs();
}
static void run_set_nation_cases(void)
{
    run_choice_wrapper_cases(set_nation, PORT_SIZEOF_GAMEWIN
                                             + EUROPEAN_NATION_COUNT * (int)sizeof(RECT) + 2 * 2);
}
static void run_set_difficulty_cases(void)
{
    run_choice_wrapper_cases(set_difficulty,
                             PORT_SIZEOF_GAMEWIN + DIFFICULTY_LEVELS * (int)sizeof(RECT) + 2 * 2);
}
static void run_customize_cases(void)
{
    run_choice_wrapper_cases(customize, PORT_SIZEOF_GAMEWIN + CUSTOMIZE_BOXES * (int)sizeof(RECT)
                                            + 2 * CUSTOMIZE_CHOICES * 2);
}

WINDOW_RUNNER(win_disable_1010_e459)
SILENT_RUNNER(MSDoAllTasks_1010_e5bd)
WINDOW_RUNNER(win_enable_1010_e4d4)
SILENT_RUNNER(MSDoAllTasks_1008_ce3f)
SILENT_RUNNER(MSDoAllTasks_1048_d701)
SILENT_RUNNER(MSDoAllTasks_1050_8be7)
WINDOW_RUNNER(MSHideWindow_of_1050_8cd8)
SILENT_RUNNER(call_message_pump)
SILENT_RUNNER(MSDoAllTasks_1010_2a54)
SILENT_RUNNER(MSDoAllTasks_1058_bc15)
WINDOW_RUNNER(MSHideWindow_of_1048_d4d5)
NUMBER_RUNNER(MSWaitTicks_1048_dbd6)
WINDOW_RUNNER(win_center_1050_851f)
SILENT_RUNNER(MSDoAllTasks_1030_e5fe)
SILENT_RUNNER(MSDoAllTasks_1038_e2a2)
SILENT_RUNNER(MSDoAllTasks_1040_ac99)
SILENT_RUNNER(MSDoAllTasks_1060_6149)
ANSWERING_RUNNER(MSDoTask_1030_e630)
SILENT_RUNNER(MSFlushInput_1008_cefc)
WINDOW_RUNNER(MSHideWindow_of_1030_e647)
NUMBER_RUNNER(MSWaitTicks_1010_e5f6)
WINDOW_RUNNER(win_center_1030_e5d9)
WINDOW_RUNNER(win_hide_1008_d0bc)
WINDOW_RUNNER(win_set_focus)
WINDOW_RUNNER(win_show)
SILENT_RUNNER(MSDoAllTasks_1020_ac2d)
SILENT_RUNNER(MSDoAllTasks_1060_86b6)
ANSWERING_RUNNER(MSDoTask_1010_2b2a)
ANSWERING_RUNNER(MSDoTask_1040_a7f5)
ANSWERING_RUNNER(MSDoTask_1048_db08)
ANSWERING_RUNNER(MSDoTask_1050_8d23)
SILENT_RUNNER(MSFlushInput_1060_6713)
ANSWERING_RUNNER(MSGetTicks_1008_cee5)
ANSWERING_RUNNER(MSGetTicks_1010_2bbf)
ANSWERING_RUNNER(MSGetTicks_1040_aaa0)
ANSWERING_RUNNER(MSGetTicks_1060_87d0)
WINDOW_RUNNER(MSHideWindow_of_1010_2b41)
WINDOW_RUNNER(MSHideWindow_of_1040_a80c)
WINDOW_RUNNER(MSSetFocus_of_1010_eb8f)
WINDOW_RUNNER(MSSetFocus_of_1048_e0cd)
WINDOW_RUNNER(MSShowWindow_of_1010_29c1)
WINDOW_RUNNER(MSShowWindow_of_1050_8ff2)
WINDOW_RUNNER(MSShowWindow_of_1060_8623)
WINDOW_RUNNER(dialog_dispose_window_1050_906a)

/* EventWin_Modal
 * case:   as for a system case, the window object's being the window whose loop runs; the
 *         system's answer is how many tasks are handled before a handler ends the loop.
 * answer: as for a system case, the pair being whether the window's loop still runs and
 *         whether the game has a modal window afterwards; each task noted with the game's
 *         modal window, WINDOW_OBJECT_MARK for the window object.
 * The handler ends both the window's loop and the game's modal wait, so that one handler
 * serves every modal loop. */
#define WINDOW_OBJECT_MARK 0x57494e00

static EventWin *window_of_the_loop;

static void end_modal_after_the_tasks_asked(struct noted_call *note)
{
    note->long_number = g_modal_win == (EventWin *)&window_object ? WINDOW_OBJECT_MARK
                                                                   : (far_ref)g_modal_win;
    if (++tasks_handled != (int)given.system_answer)
        return;
    EventWin_EndModal(window_of_the_loop);
    g_modal_done = 1;
}

static void run_EventWin_Modal_cases(void)
{
    do_task_listener = end_modal_after_the_tasks_asked;
    window_of_the_loop = (EventWin *)&window_object;
    while (read_system_case()) {
        tasks_handled = 0;
        EventWin_Modal((EventWin *)&window_object);
        write_system_answer_with_pair(0, ((EventWin *)&window_object)->running, g_modal_win != 0);
    }
    do_task_listener = 0;
}

/* SuperWin_GoAway
 * case:   as for a system case. The window as large as the desktop is the case's window
 *         object, the window shown over it has the window SHOWN_OVER_DESKTOP, and each byte of
 *         the colours saved is the low byte of its place.
 * answer: as for a system case. */
#define SHOWN_OVER_DESKTOP 0x53484f00
#define SAVED_COLOR_BYTES (0xec * BYTES_OF_A_COLOR)

static char window_going_away[PORT_SIZEOF_GAMEWIN + PORT_SIZEOF_EVENTWIN + SAVED_COLOR_BYTES];

static void run_SuperWin_GoAway_cases(void)
{
    DialogWin *shown = (DialogWin *)(window_going_away + PORT_DIALOG_BASE);
    DialogWin *backdrop = (DialogWin *)(window_going_away + PORT_SIZEOF_GAMEWIN);
    unsigned char *saved_colors =
        (unsigned char *)window_going_away + PORT_SIZEOF_GAMEWIN + PORT_SIZEOF_EVENTWIN;
    int place;

    while (read_system_case()) {
        fill_with_pattern(window_going_away, sizeof window_going_away, 42);
        shown->win = (void *)SHOWN_OVER_DESKTOP;
        *backdrop = window_object;
        for (place = 0; place < SAVED_COLOR_BYTES; place++)
            saved_colors[place] = (unsigned char)place;
        SuperWin_GoAway((SuperWin *)window_going_away);
        window_object = *backdrop;
        write_system_answer(0);
    }
}

/* load_game_file
 * Each case loads a baseline saved game first, over map planes of LOAD_PLANE_BYTES apart
 * from one another, so that what a failed load leaves behind is known; then the system
 * calls noted are forgotten and the case's game is loaded. Planes the routine asks for are
 * heap.c's one block, so the four are the same memory there; the cases that ask for them
 * have four planes alike. The seam block is LOAD_SEAM_HANDLE's, holding its place in each
 * byte, and the steps of the sides are the drawn map's.
 * case:   the read that fails, counted from nought (16-bit; past the last read for none);
 *         what opening the file answers (16-bit); the bytes of each map plane, the map's
 *         width and height before the case's load (16-bit each); whether the cheat menu is
 *         shown (16-bit); the clock's ticks (32-bit); the baseline game's bytes of each map
 *         plane (16-bit); the baseline file and the case's file, LOAD_STREAM_BYTES each
 * answer: the routine's result (16-bit); how many calls were made on the system (one
 *         byte) and the calls; the calls on files as the files group notes them; how many
 *         reads were asked; the map's width and height (16-bit each) and the bytes of each
 *         plane (32-bit); the music, event music and sound switches (16-bit each); whether
 *         the game's disc is noted in the drive (16-bit); how many calls were made on the
 *         players of the disc and of sounds (16-bit); the nations' colours; the generator's
 *         state; the seam block's LOAD_SEAM_BYTES; then the game saved again: how many
 *         bytes were written (32-bit) and the first LOAD_STREAM_BYTES of them, nought after
 *         the last and in place of the UNSET_BYTE_COUNT bytes save_game never sets */
#define LOAD_STREAM_BYTES 6144
#define LOAD_PLANE_BYTES 64
#define LOAD_HEAP_HANDLE 5
#define LOAD_SEAM_HANDLE 11
#define LOAD_SEAM_BYTES (LOAD_PLANE_BYTES * 4)
#define LOAD_UNSET_BYTES_FROM_THE_END (0x378 + 2 + 4 + 4)
#define LOAD_UNSET_BYTE_COUNT 4
#define LOAD_CHEAT_MENU_FLAG 0x2000
#define LOAD_FILE_NAME "GAME02.SAV"
#define LOAD_SAVE_VERSION 0x49
#define LOAD_MAIN_WINDOW 0x4d41494e
#define LOAD_MENU_HANDLE 0x4c

struct load_case {
    i16 failing_read;
    i16 file_answer;
    i16 map_bytes;
    i16 width;
    i16 height;
    i16 is_cheat_menu_shown;
    i32 ticks;
    i16 baseline_map_bytes;
    unsigned char baseline[LOAD_STREAM_BYTES];
    unsigned char stream[LOAD_STREAM_BYTES];
} __attribute__((packed));

extern void serve_reads_from(const unsigned char *bytes, int failing_read);
extern int scripted_reads_asked(void);
extern void collect_writes_into(unsigned char *bytes, long capacity);
extern long collected_write_count(void);
extern i16 player_calls_made;

/* The copy the routine makes of the map's size. */
__attribute__((weak)) void MSCopyMem(void *source, void *destination, long count)
{
    __builtin_memmove(destination, source, (unsigned long)count);
}

static unsigned char loaded_planes[4][LOAD_PLANE_BYTES];
static unsigned char asked_for_planes[LOAD_PLANE_BYTES];
static unsigned char loaded_seams[LOAD_SEAM_BYTES];
static unsigned char saved_again[LOAD_STREAM_BYTES];
static struct load_case load_given;

static void set_up_the_loaded_map(i16 map_bytes)
{
    int place;

    g_plane0 = loaded_planes[0];
    g_plane1 = loaded_planes[1];
    g_plane2 = loaded_planes[2];
    g_plane3 = loaded_planes[3];
    g_map_bytes = (unsigned short)map_bytes;
    memory_by_handle[LOAD_HEAP_HANDLE] = asked_for_planes;
    for (place = 0; place < LOAD_SEAM_BYTES; place++)
        loaded_seams[place] = (unsigned char)place;
    memory_by_handle[LOAD_SEAM_HANDLE] = loaded_seams;
    g_seam_handle = LOAD_SEAM_HANDLE;
    __builtin_memcpy(g_ortho_dx, side_columns, SIDE_STEPS);
    __builtin_memcpy(g_ortho_dy, side_rows, SIDE_STEPS);
    g_map_mode = 0;
}

static void load_the_baseline(char *name)
{
    set_up_the_loaded_map(load_given.baseline_map_bytes);
    answer_file_calls_with(1);
    serve_reads_from(load_given.baseline, -1);
    load_game_file(name);
}

static void write_the_game_saved_again(char *name)
{
    i32 written;

    __builtin_memset(saved_again, 0, sizeof saved_again);
    answer_file_calls_with(1);
    collect_writes_into(saved_again, LOAD_STREAM_BYTES);
    save_game(name);
    written = (i32)collected_write_count();
    collect_writes_into(0, 0);
    if (written >= LOAD_UNSET_BYTES_FROM_THE_END && written <= LOAD_STREAM_BYTES)
        __builtin_memset(saved_again + written - LOAD_UNSET_BYTES_FROM_THE_END, 0,
                         LOAD_UNSET_BYTE_COUNT);
    write_exactly(&written, sizeof written);
    write_exactly(saved_again, sizeof saved_again);
}

static void run_load_game_file_cases(void)
{
    char name[] = LOAD_FILE_NAME;
    i16 result;

    __builtin_memcpy(g_save_magic, "COLONIZE", 9);
    g_save_version = LOAD_SAVE_VERSION;
    while (read_exactly(&load_given, sizeof load_given)) {
        fill_with_pattern(&g_main_win, sizeof g_main_win, 47);
        ((Screen *)&g_main_win)->win = (void *)LOAD_MAIN_WINDOW;
        ((EventWin *)&g_main_win)->menu = (void *)&g_menu_owner;
        g_menu_owner.hmenu = LOAD_MENU_HANDLE;
        ticks_to_report = load_given.ticks;
        generator_state = 0;
        g_cd_is_game_disc = 0;
        load_the_baseline(name);

        set_up_the_loaded_map(load_given.map_bytes);
        g_map_size.w = load_given.width;
        g_map_size.h = load_given.height;
        if (load_given.is_cheat_menu_shown)
            g_game.game_flags |= LOAD_CHEAT_MENU_FLAG;
        else
            g_game.game_flags &= ~LOAD_CHEAT_MENU_FLAG;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        player_calls_made = 0;
        answer_file_calls_with(load_given.file_answer);
        serve_reads_from(load_given.stream, load_given.failing_read);
        result = (i16)load_game_file(name);

        write_i16(result);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
        write_file_calls_noted();
        write_i16(scripted_reads_asked());
        serve_reads_from(0, 0);
        write_i16(g_map_size.w);
        write_i16(g_map_size.h);
        write_exactly(&g_map_bytes, 4);
        write_i16(g_sound_music);
        write_i16(g_sound_event_music);
        write_i16(g_sound_effects);
        write_i16(g_cd_is_game_disc);
        write_i16(player_calls_made);
        write_exactly(g_nation_colour, 4);
        write_generator_state();
        write_exactly(loaded_seams, sizeof loaded_seams);
        write_the_game_saved_again(name);
    }
}

/* SuperWin_Execute
 * case:   as for a focus case, then how many tasks are handled before a handler ends the
 *         game's modal wait (one byte). The window's drawing port draws on
 *         SUPER_WINDOW_SURFACE over SUPER_WINDOW_BOUNDS.
 * answer: as for a system case, the pair being whether the window's own loop still runs and
 *         whether the game's modal wait is done afterwards. */
#define SUPER_WINDOW_SURFACE 0x53555000

static const RECT super_window_bounds = { 0, 0, 640, 480 };

static void run_SuperWin_Execute_cases(void)
{
    unsigned char tasks;
    EventWin *events = (EventWin *)game_window.dialog;

    do_task_listener = end_modal_after_the_tasks_asked;
    window_of_the_loop = events;
    while (read_focus_case() && read_exactly(&tasks, 1)) {
        __builtin_memset(&game_window, 0, sizeof game_window);
        ((GRPort *)game_window.port)->win = (void *)SUPER_WINDOW_SURFACE;
        ((GRPort *)game_window.port)->bounds = super_window_bounds;
        *(DialogWin *)game_window.dialog = window_object;
        given.system_answer = tasks;
        tasks_handled = 0;
        g_modal_done = 0;
        SuperWin_Execute((SuperWin *)&game_window);
        window_object = *(DialogWin *)game_window.dialog;
        write_system_answer_with_pair(0, events->running, g_modal_done);
    }
    do_task_listener = 0;
}
WINDOW_RUNNER(win_center_1008_dacd)
WINDOW_RUNNER(win_center_1010_299c)
WINDOW_RUNNER(win_center_1020_abcb)
WINDOW_RUNNER(win_center_1040_a778)
WINDOW_RUNNER(win_center_1048_d80b)
WINDOW_RUNNER(win_center_1060_60e7)
WINDOW_RUNNER(win_disable_1050_8c93)
WINDOW_RUNNER(win_enable_1050_82e1)
SILENT_RUNNER(MSDoAllTasks_1038_887b)
ANSWERING_RUNNER(MSDoTask_1060_87e7)
ANSWERING_RUNNER(MSDoTask_1060_add3)
SILENT_RUNNER(MSFlushInput_1010_e5aa)
SILENT_RUNNER(MSFlushInput_1050_8d10)
SILENT_RUNNER(MSFlushInput_1058_bba6)
ANSWERING_RUNNER(MSGetTicks_1050_8cf9)
WINDOW_RUNNER(MSHideWindow_of_1010_eb6e)
WINDOW_RUNNER(MSHideWindow_of_1020_ac40)
WINDOW_RUNNER(MSHideWindow_of_1060_691b)
WINDOW_RUNNER(MSHideWindow_of_1060_87fe)
WINDOW_RUNNER(MSSetFocus_of_1008_d136)
WINDOW_RUNNER(MSSetFocus_of_1038_e53e)
WINDOW_RUNNER(MSSetFocus_of_1040_b07b)
WINDOW_RUNNER(MSSetFocus_of_1050_954c)
WINDOW_RUNNER(MSSetFocus_of_1058_c508)
WINDOW_TITLE_RUNNER(MSSetWinTitle_of_1008_dbb3)
WINDOW_TITLE_RUNNER(MSSetWinTitle_of_1010_edd2)
WINDOW_TITLE_RUNNER(MSSetWinTitle_of_1038_e517)
WINDOW_TITLE_RUNNER(MSSetWinTitle_of_1058_c555)
WINDOW_RUNNER(MSShowWindow_of_1010_f0a0)
WINDOW_RUNNER(MSShowWindow_of_1020_b106)
WINDOW_RUNNER(MSShowWindow_of_1030_ef7f)
WINDOW_RUNNER(MSShowWindow_of_1038_8c1b)
WINDOW_RUNNER(MSShowWindow_of_1040_b3ca)
WINDOW_RUNNER(MSShowWindow_of_1048_ecce)
WINDOW_RUNNER(MSShowWindow_of_1058_c6e8)
WINDOW_RUNNER(MSShowWindow_of_1060_6ce9)
NUMBER_RUNNER(MSWaitTicks_1010_2d59)
NUMBER_RUNNER(MSWaitTicks_1020_a9c5)
NUMBER_RUNNER(MSWaitTicks_1038_8927)
NUMBER_RUNNER(MSWaitTicks_1038_e2f1)
WINDOW_RUNNER(dialog_dispose_window_1010_ef10)
/* Screen_dtor: as a system case, on the window object's Screen. */
extern void unmake_screen(void *screen) __asm__("_ZN6ScreenD1Ev");
static void run_Screen_dtor_cases(void)
{
    while (read_system_case()) {
        unmake_screen(THE_WINDOW);
        write_system_answer(0);
    }
}
/* EventWin_dtor_1008_d632, DialogWin_dtor_1008_e575: as system cases, on the window object. */
extern void unmake_event_window(void *window) __asm__("_ZN8EventWinD1Ev");
extern void unmake_dialog_window(void *window) __asm__("_ZN9DialogWinD1Ev");
static void run_EventWin_dtor_1008_d632_cases(void)
{
    while (read_system_case()) {
        unmake_event_window(THE_WINDOW);
        write_system_answer(0);
    }
}
static void run_DialogWin_dtor_1008_e575_cases(void)
{
    while (read_system_case()) {
        unmake_dialog_window(THE_WINDOW);
        write_system_answer(0);
    }
}
/* GameWin_dtor_1008_d965: as a system case, on the game window, whose dialog window is
 * the window object and is put back where the answer is written from. */
extern void unmake_game_window(void *window) __asm__("_ZN7GameWinD1Ev");
#define GAME_WINDOW_ENDING_RUNNER(routine, unmake) \
    static void run_##routine##_cases(void) \
    { \
        while (read_system_case()) { \
            *(DialogWin *)game_window.dialog = window_object; \
            unmake(&game_window); \
            window_object = *(DialogWin *)game_window.dialog; \
            write_system_answer(0); \
        } \
    }
extern void unmake_debug_window(void *window) __asm__("_ZN8DebugWinD1Ev");
GAME_WINDOW_ENDING_RUNNER(GameWin_dtor_1008_d965, unmake_game_window)
GAME_WINDOW_ENDING_RUNNER(DebugWin_dtor, unmake_debug_window)

/* An image button's pictures, whose surfaces the notes of their letting go show. */
#define RELEASED_PICTURE_SURFACE 0x0b0b0001
#define PRESSED_PICTURE_SURFACE 0x0b0b0002
static ColChild child_window_object;
/* The information panel's, the map's and the small map's window objects. */
#define STAT_WINDOW_BYTES 0x7a0
#define STAT_WINDOW_PICTURE 0x77a
static unsigned char stat_window_object[STAT_WINDOW_BYTES] __attribute__((aligned(4)));
static MapWin map_window_object;
static MiniWin mini_window_object;
extern void make_stat_window(void *window) __asm__("_ZN7StatWinC1Ev");
extern void unmake_stat_window(void *window) __asm__("_ZN7StatWinD1Ev");
extern void make_map_window(void *window) __asm__("_ZN6MapWinC1Ev");
extern void unmake_map_window(void *window) __asm__("_ZN6MapWinD1Ev");
extern void make_mini_window(void *window) __asm__("_ZN7MiniWinC1Ev");
extern void unmake_mini_window(void *window) __asm__("_ZN7MiniWinD1Ev");

/* ColChild_dtor_1008_e972: as a system case, on a child window object whose game window
 * is the game window's above, and whose button that makes it small has the first number
 * given as its handle, is the first control of the window when the second number given
 * is not nought and in no window otherwise, and has the third number given as its id.
 * The answer's number is whether the button is still the window's first control. */
#define MINIMIZE_BUTTON_KIND 6
extern void unmake_child_window(void *window) __asm__("_ZN8ColChildD1Ev");
/* Sets a child window object of `object_bytes` bytes to be let go of as above. */
static void set_child_window_to_end(ColChild *child, int object_bytes)
{
    GameWin *window = (GameWin *)child->gamewin;
    DialogWin *dialog = (DialogWin *)window->dialog;
    SImageButton *button = (SImageButton *)child->btn;

    __builtin_memset(child, 0, object_bytes);
    *window = game_window;
    *dialog = window_object;
    dialog->first_ctl = (struct DlgControl *)button;
    button->kind = MINIMIZE_BUTTON_KIND;
    button->id = given.numbers[2];
    button->hwnd = given.numbers[0];
    button->win = given.numbers[1] != 0 ? (void *)dialog : 0;
    ((GRPort *)button->up)->win = (void *)RELEASED_PICTURE_SURFACE;
    ((GRPort *)button->down)->win = (void *)PRESSED_PICTURE_SURFACE;
}

static void write_child_window_ended(ColChild *child)
{
    GameWin *window = (GameWin *)child->gamewin;
    DialogWin *dialog = (DialogWin *)window->dialog;

    window_object = *dialog;
    write_system_answer(window_object.first_ctl == (struct DlgControl *)child->btn);
}

static void run_ColChild_dtor_1008_e972_cases(void)
{
    while (read_system_case()) {
        set_child_window_to_end(&child_window_object, sizeof child_window_object);
        unmake_child_window(&child_window_object);
        write_child_window_ended(&child_window_object);
    }
}

/* StatWin_dtor, MapWin_dtor, MiniWin_dtor: as ColChild_dtor_1008_e972, for the
 * information panel, whose picture's surface the notes of its letting go show, the map,
 * and the small map, whose menu is the menu's above. */
#define STAT_PICTURE_SURFACE 0x0b0b0003
static void run_StatWin_dtor_cases(void)
{
    ColChild *child = (ColChild *)stat_window_object;
    GRPort *picture = (GRPort *)(stat_window_object + STAT_WINDOW_PICTURE);

    while (read_system_case()) {
        set_child_window_to_end(child, sizeof stat_window_object);
        picture->win = (void *)STAT_PICTURE_SURFACE;
        unmake_stat_window(stat_window_object);
        write_child_window_ended(child);
    }
}

static void run_MapWin_dtor_cases(void)
{
    ColChild *child = (ColChild *)&map_window_object;

    while (read_system_case()) {
        set_child_window_to_end(child, sizeof map_window_object);
        unmake_map_window(&map_window_object);
        write_child_window_ended(child);
    }
}

static void run_MiniWin_dtor_cases(void)
{
    ColChild *child = (ColChild *)&mini_window_object;

    while (read_system_case()) {
        set_child_window_to_end(child, sizeof mini_window_object);
        mini_window_object.menu = menu.hmenu;
        unmake_mini_window(&mini_window_object);
        write_child_window_ended(child);
    }
}

/* SuperWin_dtor: as a system case, on a window object that shows a picture over the
 * desktop, whose game window is the game window's above, whose window as large as the
 * desktop is the long number given, and whose mark of being open is the first number
 * given. The answer's number is the mark afterwards. */
static SuperWin super_window;
extern void unmake_super_window(void *window) __asm__("_ZN8SuperWinD1Ev");
static void run_SuperWin_dtor_cases(void)
{
    GameWin *window = (GameWin *)super_window.gamewin;

    while (read_system_case()) {
        __builtin_memset(&super_window, 0, sizeof super_window);
        *window = game_window;
        *(DialogWin *)window->dialog = window_object;
        ((DialogWin *)super_window.win)->win = (void *)given.long_number;
        g_super_win_open = given.numbers[0];
        unmake_super_window(&super_window);
        window_object = *(DialogWin *)window->dialog;
        write_system_answer(g_super_win_open);
    }
}

/* Screen_ctor, EventWin_ctor_1008_d500, DialogWin_ctor_1008_e502: making the parts of a
 * dialog window object, every byte of which held the same byte before.
 * case:   that byte
 * answer: each field the port keeps, in the class's order and at its width, then how many
 *         bytes of the fields it does not keep changed (16-bit) */
extern void make_screen(void *window) __asm__("_ZN6ScreenC1Ev");
extern void make_event_window(void *window) __asm__("_ZN8EventWinC1Ev");
extern void make_dialog_window(void *window) __asm__("_ZN9DialogWinC1Ev");

static int bytes_unlike(const void *bytes, int count, unsigned char like)
{
    int unlike = 0;
    int position;

    for (position = 0; position < count; position++)
        unlike += ((const unsigned char *)bytes)[position] != like;
    return unlike;
}

/* The parts of an event window object, which a dialog window's start with. */
static void write_event_window_parts(DialogWin *w)
{
    write_exactly(&w->style, sizeof w->style);
    write_exactly(&w->ctable, sizeof w->ctable);
    write_exactly(&w->win, sizeof w->win);
    write_exactly(&w->fa, sizeof w->fa);
    write_exactly(&w->disabled, sizeof w->disabled);
    write_exactly(&w->on_mousemove, (char *)&w->f69 - (char *)&w->on_mousemove);
    write_exactly(&w->menu, sizeof w->menu);
    write_exactly(&w->min_track_w, (char *)&w->menu_handler - (char *)&w->min_track_w);
    write_exactly(&w->menu_handler, sizeof w->menu_handler);
    write_exactly(&w->command_handler, sizeof w->command_handler);
    write_exactly(&w->ldown, sizeof w->ldown);
    write_exactly(&w->rdown, sizeof w->rdown);
}

/* How many bytes of an event window object's fields the port does not keep changed. */
static int event_window_unkept_bytes_changed(DialogWin *w, unsigned char before)
{
    return bytes_unlike(&w->f69, sizeof w->f69, before)
           + bytes_unlike(&w->hpos, sizeof w->hpos + sizeof w->vpos, before);
}

static void write_window_parts(DialogWin *w, unsigned char before)
{
    write_event_window_parts(w);
    write_exactly(&w->first_ctl, sizeof w->first_ctl);
    write_exactly(&w->ok_btn, sizeof w->ok_btn);
    write_exactly(&w->cancel_btn, sizeof w->cancel_btn);
    write_exactly(&w->keyboard_nav, sizeof w->keyboard_nav);
    write_i16(event_window_unkept_bytes_changed(w, before)
              + bytes_unlike(&w->f99, sizeof w->f99, before));
}

#define WINDOW_PARTS_RUNNER(routine, make) \
    static void run_##routine##_cases(void) \
    { \
        unsigned char before; \
\
        while (read_exactly(&before, 1)) { \
            __builtin_memset(&window_object, before, sizeof window_object); \
            make(&window_object); \
            write_window_parts(&window_object, before); \
        } \
    }
WINDOW_PARTS_RUNNER(Screen_ctor, make_screen)
WINDOW_PARTS_RUNNER(EventWin_ctor_1008_d500, make_event_window)
WINDOW_PARTS_RUNNER(DialogWin_ctor_1008_e502, make_dialog_window)

/* GameWin_ctor_1008_d8ee, DebugWin_ctor: making a game window object, every byte of which
 * held the same byte before.
 * case:   that byte
 * answer: the drawing port's bytes after the pointer to its class's routines, which the C
 *         port sets to a tag of its own; the dialog window's parts as above; the routine
 *         that lays the window out (32-bit) */
extern void make_game_window(void *window) __asm__("_ZN7GameWinC1Ev");
extern void make_debug_window(void *window) __asm__("_ZN8DebugWinC1Ev");
static void write_game_window_parts(GameWin *window, unsigned char before)
{
    GRPort *port = (GRPort *)window->port;

    write_exactly((char *)port + sizeof port->vptr, sizeof *port - sizeof port->vptr);
    write_window_parts((DialogWin *)window->dialog, before);
    write_exactly(&window->relayout, sizeof window->relayout);
}
#define GAME_WINDOW_MAKING_RUNNER(routine, make) \
    static void run_##routine##_cases(void) \
    { \
        unsigned char before; \
\
        while (read_exactly(&before, 1)) { \
            __builtin_memset(&game_window, before, sizeof game_window); \
            make(&game_window); \
            write_game_window_parts(&game_window, before); \
        } \
    }
GAME_WINDOW_MAKING_RUNNER(GameWin_ctor_1008_d8ee, make_game_window)
GAME_WINDOW_MAKING_RUNNER(DebugWin_ctor, make_debug_window)

/* ColChild_ctor_1008_e67b: making a child window object, every byte of which held the same
 * byte before.
 * case:   that byte
 * answer: the game window's parts as above; whether the window has a message of its own
 *         and of which kind (one byte each); the button that makes it small, each of its
 *         pictures without the pointer to its class's routines; how many of the object's
 *         other bytes changed (16-bit) */
extern void make_child_window(void *window) __asm__("_ZN8ColChildC1Ev");

static void write_image_button(const SImageButton *button)
{
    const GRPort *released = (const GRPort *)button->up;
    const GRPort *pressed = (const GRPort *)button->down;

    write_exactly(button, sizeof(DlgControl));
    write_exactly(&button->on_click, sizeof button->on_click + sizeof button->on_rclick);
    write_exactly((const char *)released + sizeof released->vptr,
                  sizeof *released - sizeof released->vptr);
    write_exactly((const char *)pressed + sizeof pressed->vptr,
                  sizeof *pressed - sizeof pressed->vptr);
    write_exactly(&button->ctable, sizeof button->ctable);
    write_exactly(&button->reinit_faces, sizeof button->reinit_faces + sizeof button->pad_73);
}

/* Writes a child window object's parts, every byte of which held `before`: the game
 * window's parts, whether it has a message of its own and of which kind, and the button
 * that makes it small. */
static void write_child_window_parts(const ColChild *child, unsigned char before)
{
    write_game_window_parts((GameWin *)child->gamewin, before);
    write_exactly(&child->active, sizeof child->active + sizeof child->kind);
    write_image_button((const SImageButton *)child->btn);
}

/* Writes how many bytes of a child window object of `object_bytes` bytes changed from
 * `before`, besides its game window, its button that makes it small, whether it has a
 * message and of which kind, and the `kept_bytes` bytes from `kept_start` that a class
 * derived from it writes itself. */
static void write_other_child_window_bytes_changed(const void *object, int object_bytes,
                                                   unsigned char before, int kept_start,
                                                   int kept_bytes)
{
    const char *bytes = (const char *)object;
    const int own_fields_start = __builtin_offsetof(ColChild, title);
    const int button_start = __builtin_offsetof(ColChild, btn);
    const int fields_after_kind = __builtin_offsetof(ColChild, dropped);
    const int kept_end = kept_start + kept_bytes;

    write_i16(bytes_unlike(bytes + own_fields_start, button_start - own_fields_start, before)
              + bytes_unlike(bytes + fields_after_kind, kept_start - fields_after_kind, before)
              + bytes_unlike(bytes + kept_end, object_bytes - kept_end, before));
}

/* Makes a child window object of a class, every byte of which held the same byte before,
 * and writes its parts, the parts its class adds (by `write_added`, from the `added_bytes`
 * bytes at `added_start`), and how many of its other bytes changed. */
#define CHILD_WINDOW_MAKING_RUNNER(routine, object, make, added_start, added_bytes, write_added) \
    static void run_##routine##_cases(void) \
    { \
        unsigned char before; \
\
        while (read_exactly(&before, 1)) { \
            __builtin_memset(&object, before, sizeof object); \
            make(&object); \
            write_child_window_parts((const ColChild *)&object, before); \
            write_added((const char *)&object + (added_start), added_bytes); \
            write_other_child_window_bytes_changed(&object, sizeof object, before, \
                                                   added_start, added_bytes); \
        } \
    }

static void write_nothing(const void *bytes, int count)
{
    (void)bytes;
    (void)count;
}

static void write_picture(const void *picture, int count)
{
    const GRPort *port = (const GRPort *)picture;

    write_exactly((const char *)port + sizeof port->vptr, count - sizeof port->vptr);
}

CHILD_WINDOW_MAKING_RUNNER(ColChild_ctor_1008_e67b, child_window_object, make_child_window,
                           sizeof child_window_object, 0, write_nothing)

/* StatWin_ctor, MapWin_ctor, MiniWin_ctor: as ColChild_ctor_1008_e67b, for the
 * information panel, the map and the small map. The answer adds, before the count of
 * other bytes changed, the panel's picture without the pointer to its class's routines,
 * and the small map's menu. */
CHILD_WINDOW_MAKING_RUNNER(StatWin_ctor, stat_window_object, make_stat_window,
                           STAT_WINDOW_PICTURE, sizeof(GRPort), write_picture)
CHILD_WINDOW_MAKING_RUNNER(MapWin_ctor, map_window_object, make_map_window,
                           sizeof map_window_object, 0, write_nothing)
CHILD_WINDOW_MAKING_RUNNER(MiniWin_ctor, mini_window_object, make_mini_window,
                           __builtin_offsetof(MiniWin, menu), sizeof mini_window_object.menu,
                           write_exactly)

/* EuropeWin_ctor: as ColChild_ctor_1008_e67b, for the Europe window. The answer adds,
 * before the count of other bytes changed, the region, the three buttons and the image
 * button as the class holds them (the image button's pictures without the pointer to
 * their class's routines), and the picture without that pointer.
 *
 * EuropeWin_dtor: as ColChild_dtor_1008_e972, for the Europe window, whose controls follow
 * the button that makes it small in the window's list in the order the object holds them,
 * each with the id after the one before and, after that button, the handle given and the
 * ones after it. The image button's and the window's pictures have surfaces the notes of
 * their letting go show. The answer's number is which of the controls, counted from one,
 * is the window's first afterwards: nought for none, one past the last for another. */
#define EUROPE_WINDOW_BYTES 0x8aa
#define EUROPE_WINDOW_REGION 0x77c
#define EUROPE_WINDOW_CONTROLS 6
#define EUROPE_PICTURE_SURFACE 0x0b0b0005
static unsigned char europe_window_object[EUROPE_WINDOW_BYTES] __attribute__((aligned(4)));
extern void make_europe_window(void *window) __asm__("_ZN9EuropeWinC1Ev");
extern void unmake_europe_window(void *window) __asm__("_ZN9EuropeWinD1Ev");

static void write_europe_window_parts(const void *region, int count)
{
    const SButton *buttons = (const SButton *)((const char *)region + sizeof(SRegion));
    const SImageButton *image = (const SImageButton *)(buttons + 3);

    (void)count;
    write_exactly(region, sizeof(SRegion) + 3 * sizeof(SButton));
    write_image_button(image);
    write_picture(image + 1, sizeof(GRPort));
}

CHILD_WINDOW_MAKING_RUNNER(EuropeWin_ctor, europe_window_object, make_europe_window,
                           EUROPE_WINDOW_REGION,
                           EUROPE_WINDOW_BYTES - EUROPE_WINDOW_REGION,
                           write_europe_window_parts)

/* Links a child window's controls, the button that makes it small first, into the window's
 * list in the order given, each after that button with the id after the one before, the
 * handle given and the ones after it, and in the window that button is in. */
static void link_controls_to_end(DlgControl **controls, int count)
{
    int number;

    for (number = 1; number < count; number++) {
        controls[number - 1]->next = (struct DlgControl *)controls[number];
        controls[number]->id = given.numbers[2] + number;
        controls[number]->hwnd = given.handle + number - 1;
        controls[number]->win = controls[0]->win;
    }
}

static void give_image_button_picture_surfaces(SImageButton *button)
{
    ((GRPort *)button->up)->win = (void *)RELEASED_PICTURE_SURFACE;
    ((GRPort *)button->down)->win = (void *)PRESSED_PICTURE_SURFACE;
}

/* Keeps the child window's window object as the window object's above, and gives which of
 * the controls, counted from one, is its first: nought for none, one past the last for
 * another. */
static int first_control_ended(ColChild *child, DlgControl **controls, int count)
{
    int number;
    int first;

    window_object = *(DialogWin *)((GameWin *)child->gamewin)->dialog;
    first = window_object.first_ctl == 0 ? 0 : count + 1;
    for (number = 0; number < count; number++)
        if (window_object.first_ctl == (struct DlgControl *)controls[number])
            first = number + 1;
    return first;
}

static void run_EuropeWin_dtor_cases(void)
{
    ColChild *child = (ColChild *)europe_window_object;
    char *region = (char *)europe_window_object + EUROPE_WINDOW_REGION;
    SButton *buttons = (SButton *)(region + sizeof(SRegion));
    SImageButton *image = (SImageButton *)(buttons + 3);
    GRPort *picture = (GRPort *)(image + 1);
    DlgControl *controls[EUROPE_WINDOW_CONTROLS];

    controls[0] = (DlgControl *)child->btn;
    controls[1] = (DlgControl *)region;
    controls[2] = (DlgControl *)&buttons[0];
    controls[3] = (DlgControl *)&buttons[1];
    controls[4] = (DlgControl *)&buttons[2];
    controls[5] = (DlgControl *)image;
    while (read_system_case()) {
        set_child_window_to_end(child, sizeof europe_window_object);
        link_controls_to_end(controls, EUROPE_WINDOW_CONTROLS);
        give_image_button_picture_surfaces(image);
        picture->win = (void *)EUROPE_PICTURE_SURFACE;
        unmake_europe_window(europe_window_object);
        write_system_answer(first_control_ended(child, controls, EUROPE_WINDOW_CONTROLS));
    }
}

/* ColonyWin_ctor: as ColChild_ctor_1008_e67b, for the colony window. The answer adds,
 * before the count of other bytes changed, the region as the class holds it, the
 * background and terrain pictures, the three image buttons that choose the panel, the
 * buttons that buy and change, and the image button that leaves, each picture without the
 * pointer to its class's routines.
 *
 * ColonyWin_dtor: as EuropeWin_dtor, for the colony window, whose controls in the order
 * the object holds them are the button that makes it small, the region, the three image
 * buttons, the two buttons and the last image button. */
#define COLONY_WINDOW_BYTES 0xa14
#define COLONY_WINDOW_REGION 0x77a
#define COLONY_WINDOW_FLAGS 0xa08
#define COLONY_PANEL_BUTTONS 3
#define COLONY_WINDOW_CONTROLS 8
#define COLONY_BACKGROUND_SURFACE 0x0b0b0006
#define COLONY_TERRAIN_SURFACE 0x0b0b0007
static unsigned char colony_window_object[COLONY_WINDOW_BYTES] __attribute__((aligned(4)));
extern void make_colony_window(void *window) __asm__("_ZN9ColonyWinC1Ev");
extern void unmake_colony_window(void *window) __asm__("_ZN9ColonyWinD1Ev");

static void write_colony_window_parts(const void *region, int count)
{
    const GRPort *background = (const GRPort *)((const char *)region + sizeof(SRegion));
    const SImageButton *panel_buttons = (const SImageButton *)(background + 2);
    const SButton *buttons = (const SButton *)(panel_buttons + COLONY_PANEL_BUTTONS);
    int number;

    (void)count;
    write_exactly(region, sizeof(SRegion));
    write_picture(background, sizeof(GRPort));
    write_picture(background + 1, sizeof(GRPort));
    for (number = 0; number < COLONY_PANEL_BUTTONS; number++)
        write_image_button(&panel_buttons[number]);
    write_exactly(buttons, 2 * sizeof(SButton));
    write_image_button((const SImageButton *)(buttons + 2));
}

CHILD_WINDOW_MAKING_RUNNER(ColonyWin_ctor, colony_window_object, make_colony_window,
                           COLONY_WINDOW_REGION, COLONY_WINDOW_FLAGS - COLONY_WINDOW_REGION,
                           write_colony_window_parts)

static void run_ColonyWin_dtor_cases(void)
{
    ColChild *child = (ColChild *)colony_window_object;
    char *region = (char *)colony_window_object + COLONY_WINDOW_REGION;
    GRPort *background = (GRPort *)(region + sizeof(SRegion));
    GRPort *terrain = background + 1;
    SImageButton *panel_buttons = (SImageButton *)(terrain + 1);
    SButton *buttons = (SButton *)(panel_buttons + COLONY_PANEL_BUTTONS);
    SImageButton *exit_button = (SImageButton *)(buttons + 2);
    DlgControl *controls[COLONY_WINDOW_CONTROLS];
    int number;

    controls[0] = (DlgControl *)child->btn;
    controls[1] = (DlgControl *)region;
    for (number = 0; number < COLONY_PANEL_BUTTONS; number++)
        controls[2 + number] = (DlgControl *)&panel_buttons[number];
    controls[5] = (DlgControl *)&buttons[0];
    controls[6] = (DlgControl *)&buttons[1];
    controls[7] = (DlgControl *)exit_button;
    while (read_system_case()) {
        set_child_window_to_end(child, sizeof colony_window_object);
        link_controls_to_end(controls, COLONY_WINDOW_CONTROLS);
        for (number = 0; number < COLONY_PANEL_BUTTONS; number++)
            give_image_button_picture_surfaces(&panel_buttons[number]);
        give_image_button_picture_surfaces(exit_button);
        background->win = (void *)COLONY_BACKGROUND_SURFACE;
        terrain->win = (void *)COLONY_TERRAIN_SURFACE;
        unmake_colony_window(colony_window_object);
        write_system_answer(first_control_ended(child, controls, COLONY_WINDOW_CONTROLS));
    }
}

/* CDControlWin_ctor: as ColChild_ctor_1008_e67b, for the music panel. The answer adds,
 * before the count of other bytes changed, its five image buttons, its push button as the
 * class holds it, the two bytes after that, and its last image button, each picture
 * without the pointer to its class's routines.
 *
 * CDControlWin_dtor: as EuropeWin_dtor, for the music panel, whose controls in the order
 * the object holds them are the button that makes it small, the five image buttons, the
 * push button and the last image button. */
#define MUSIC_PANEL_BYTES 0xa5e
#define MUSIC_PANEL_BUTTONS 0x77a
#define MUSIC_PANEL_FLAGS 0xa56
#define MUSIC_PANEL_TRANSPORT_BUTTONS 5
#define MUSIC_PANEL_CONTROLS 8
#define MUSIC_PANEL_SPARE_BYTES 2
static unsigned char music_panel_object[MUSIC_PANEL_BYTES] __attribute__((aligned(4)));
extern void make_music_panel(void *window) __asm__("_ZN12CDControlWinC1Ev");
extern void unmake_music_panel(void *window) __asm__("_ZN12CDControlWinD1Ev");

static void write_music_panel_parts(const void *buttons, int count)
{
    const SImageButton *transport_buttons = (const SImageButton *)buttons;
    const SButton *spare_button =
        (const SButton *)(transport_buttons + MUSIC_PANEL_TRANSPORT_BUTTONS);
    const char *spare_bytes = (const char *)(spare_button + 1);
    int number;

    (void)count;
    for (number = 0; number < MUSIC_PANEL_TRANSPORT_BUTTONS; number++)
        write_image_button(&transport_buttons[number]);
    write_exactly(spare_button, sizeof *spare_button);
    write_exactly(spare_bytes, MUSIC_PANEL_SPARE_BYTES);
    write_image_button((const SImageButton *)(spare_bytes + MUSIC_PANEL_SPARE_BYTES));
}

CHILD_WINDOW_MAKING_RUNNER(CDControlWin_ctor, music_panel_object, make_music_panel,
                           MUSIC_PANEL_BUTTONS, MUSIC_PANEL_FLAGS - MUSIC_PANEL_BUTTONS,
                           write_music_panel_parts)

static void run_CDControlWin_dtor_cases(void)
{
    ColChild *child = (ColChild *)music_panel_object;
    SImageButton *transport_buttons = (SImageButton *)(music_panel_object + MUSIC_PANEL_BUTTONS);
    SButton *spare_button = (SButton *)(transport_buttons + MUSIC_PANEL_TRANSPORT_BUTTONS);
    SImageButton *close_button =
        (SImageButton *)((char *)(spare_button + 1) + MUSIC_PANEL_SPARE_BYTES);
    DlgControl *controls[MUSIC_PANEL_CONTROLS];
    int number;

    controls[0] = (DlgControl *)child->btn;
    for (number = 0; number < MUSIC_PANEL_TRANSPORT_BUTTONS; number++)
        controls[1 + number] = (DlgControl *)&transport_buttons[number];
    controls[6] = (DlgControl *)spare_button;
    controls[7] = (DlgControl *)close_button;
    while (read_system_case()) {
        set_child_window_to_end(child, sizeof music_panel_object);
        link_controls_to_end(controls, MUSIC_PANEL_CONTROLS);
        for (number = 0; number < MUSIC_PANEL_TRANSPORT_BUTTONS; number++)
            give_image_button_picture_surfaces(&transport_buttons[number]);
        give_image_button_picture_surfaces(close_button);
        unmake_music_panel(music_panel_object);
        write_system_answer(first_control_ended(child, controls, MUSIC_PANEL_CONTROLS));
    }
}

/* ReportWin_ctor: as ColChild_ctor_1008_e67b, for a report window. The answer adds, before
 * the count of other bytes changed, its image button, each picture without the pointer to
 * its class's routines. */
#define REPORT_WINDOW_BYTES 0x8b8
#define REPORT_WINDOW_CLOSE_BUTTON 0x77c
static unsigned char report_window_object[REPORT_WINDOW_BYTES] __attribute__((aligned(4)));
extern void make_report_window(void *window) __asm__("_ZN9ReportWinC1Ev");

static void write_report_window_parts(const void *close_button, int count)
{
    (void)count;
    write_image_button((const SImageButton *)close_button);
}

CHILD_WINDOW_MAKING_RUNNER(ReportWin_ctor, report_window_object, make_report_window,
                           REPORT_WINDOW_CLOSE_BUTTON, sizeof(SImageButton),
                           write_report_window_parts)

/* ReportWin_dtor: as EuropeWin_dtor, for a report window, whose controls in the order the
 * object holds them are the button that makes it small, its close button, and those of the
 * three buttons a report makes with `new` whose bit, counted from the lowest for the first,
 * is set in the handle given; the others are null.
 *
 * ReportWin_Done: as ReportWin_dtor, for closing a report that shows a report, whose modal
 * loop runs, that runs as a modal window when the long number given's low byte is not
 * nought, and while the window whose modal loop runs is marked. The answer's number is
 * that window's mark afterwards, plus one when the report's loop still runs, plus two, four
 * and eight for each of its made buttons still pointed to; its pair is which control is
 * first afterwards, as for ReportWin_dtor, and the report shown afterwards.
 *
 * ReportWin_Close, ReportWin_OnOKClick, ReportWin_LeftMouseClick,
 * ReportWin_OnTradeRouteExtraClick: as ReportWin_Done, with the report the window whose
 * event is handled when the window given is not nought and no window's event handled
 * otherwise; for ReportWin_OnTradeRouteExtraClick, which needs one, always the report. The
 * answer's number adds sixteen times what the routine gives. */
#define REPORT_MADE_BUTTONS 3
#define REPORT_WINDOW_CONTROLS (2 + REPORT_MADE_BUTTONS)
#define REPORT_SHOWN 4
#define MODAL_WINDOW_MARK 0x10607700
extern void unmake_report_window(void *window) __asm__("_ZN9ReportWinD1Ev");
extern void ReportWin_Done(ReportWin *w);

static ReportWin *const report_window = (ReportWin *)report_window_object;

static void **report_made_button(int place)
{
    void **made[REPORT_MADE_BUTTONS] = {
        &report_window->prev, &report_window->next, &report_window->extra_btn
    };
    return made[place];
}

/* Sets the report window to be let go of as above, and gives how many controls it has. */
static int set_report_window_to_end(DlgControl **controls)
{
    ColChild *child = (ColChild *)report_window_object;
    SImageButton *close_button =
        (SImageButton *)(report_window_object + REPORT_WINDOW_CLOSE_BUTTON);
    SButton *button;
    int count = 2;
    int place;

    set_child_window_to_end(child, sizeof report_window_object);
    controls[0] = (DlgControl *)child->btn;
    controls[1] = (DlgControl *)close_button;
    for (place = 0; place < REPORT_MADE_BUTTONS; place++) {
        if ((given.handle & (1 << place)) == 0)
            continue;
        button = __builtin_malloc(sizeof *button);
        __builtin_memset(button, 0, sizeof *button);
        *report_made_button(place) = button;
        controls[count++] = (DlgControl *)button;
    }
    link_controls_to_end(controls, count);
    give_image_button_picture_surfaces(close_button);
    return count;
}

static void run_ReportWin_dtor_cases(void)
{
    DlgControl *controls[REPORT_WINDOW_CONTROLS];
    int count;

    while (read_system_case()) {
        count = set_report_window_to_end(controls);
        unmake_report_window(report_window_object);
        write_system_answer(
            first_control_ended((ColChild *)report_window_object, controls, count));
    }
}

/* Closes the report as ReportWin_Done's runner sets it up, with `close`, which gives what
 * the routine gives or nought, and writes the answer. The report's event window is the
 * window whose event is handled when the window given is not nought, or when the routine
 * needs one. */
static void run_report_closing_cases(int (*close)(void), int needs_event_window)
{
    ColChild *child = (ColChild *)report_window_object;
    DialogWin *dialog = (DialogWin *)((GameWin *)child->gamewin)->dialog;
    DlgControl *controls[REPORT_WINDOW_CONTROLS];
    far_ref marks;
    int count;
    int place;
    int given_back;

    while (read_system_case()) {
        count = set_report_window_to_end(controls);
        report_window->modal = (unsigned char)given.long_number;
        report_window->kind = REPORT_SHOWN;
        dialog->running = 1;
        g_modal_win = (EventWin *)MODAL_WINDOW_MARK;
        g_current_window = needs_event_window || given.window != 0 ? (void *)dialog : 0;
        given_back = close();
        marks = (far_ref)g_modal_win + (dialog->running != 0) + (given_back << 4);
        for (place = 0; place < REPORT_MADE_BUTTONS; place++)
            if (*report_made_button(place) != 0)
                marks += 2 << place;
        write_system_answer_with_pair(marks, first_control_ended(child, controls, count),
                                      report_window->kind);
    }
}

static int close_report(void) { ReportWin_Done(report_window); return 0; }
static int ask_report_to_close(void) { return ReportWin_Close(); }
static int click_report_ok(void) { ReportWin_OnOKClick(); return 0; }
static int click_on_report(void) { ReportWin_LeftMouseClick(0, 0); return 0; }
static int click_trade_route_extra(void) { ReportWin_OnTradeRouteExtraClick(); return 0; }

static void run_ReportWin_Done_cases(void) { run_report_closing_cases(close_report, 1); }
static void run_ReportWin_Close_cases(void) { run_report_closing_cases(ask_report_to_close, 0); }
static void run_ReportWin_OnOKClick_cases(void) { run_report_closing_cases(click_report_ok, 0); }
static void run_ReportWin_LeftMouseClick_cases(void)
{
    run_report_closing_cases(click_on_report, 0);
}
static void run_ReportWin_OnTradeRouteExtraClick_cases(void)
{
    run_report_closing_cases(click_trade_route_extra, 1);
}

/* label_remove_label, europe_remove_label: as a system case, on the colony screen's and the
 * Europe screen's label, which is a copy of the game window above made with `new` when the
 * first number given is not nought and none otherwise. The colony screen's label names the
 * second and third numbers given and the long number's low word, the Europe screen's the
 * second number. The answer's number is the high word of what is named last afterwards over
 * whether a label is still pointed to, and its pair what is named first afterwards. */
extern void label_remove_label(void);
extern void europe_remove_label(void);

static GameWin *label_made_as_given(void)
{
    GameWin *label;

    if (given.numbers[0] == 0)
        return 0;
    label = __builtin_malloc(sizeof *label);
    *label = game_window;
    return label;
}

static long label_answer(i16 named_last, const GameWin *label)
{
    return ((long)(unsigned short)named_last << 16) | (label != 0);
}

static void run_label_remove_label_cases(void)
{
    while (read_system_case()) {
        g_colony_popup = label_made_as_given();
        g_labelled_building = given.numbers[1];
        g_labelled_goods = given.numbers[2];
        g_labelled_cell = (i16)given.long_number;
        label_remove_label();
        write_system_answer_with_pair(label_answer(g_labelled_cell, g_colony_popup),
                                      g_labelled_building, g_labelled_goods);
    }
}

static void run_europe_remove_label_cases(void)
{
    while (read_system_case()) {
        g_europe_popup = label_made_as_given();
        g_europe_popup_id = given.numbers[1];
        europe_remove_label();
        write_system_answer_with_pair(label_answer(0, g_europe_popup), g_europe_popup_id, 0);
    }
}

/* CloseBackdrop: as a system case, on the window that covers the desktop, which is a copy
 * of the window object above made with `new` when the first number given is not nought,
 * and none otherwise, while popups open over a marked window. The answer's number is one
 * when a backdrop is still pointed to, plus two when popups open over the main window. */
#define POPUP_PARENT_MARK 0x10607800
extern void CloseBackdrop(void);
extern EventWin *g_backdrop_win;

static void run_CloseBackdrop_cases(void)
{
    EventWin *backdrop;

    while (read_system_case()) {
        backdrop = 0;
        if (given.numbers[0] != 0) {
            backdrop = __builtin_malloc(sizeof *backdrop);
            __builtin_memcpy(backdrop, &window_object, sizeof *backdrop);
        }
        g_backdrop_win = backdrop;
        g_popup_owner = (EventWin *)POPUP_PARENT_MARK;
        CloseBackdrop();
        write_system_answer((g_backdrop_win != 0)
                            + 2 * (g_popup_owner == (EventWin *)&g_main_win));
    }
}

/* OpenBackdrop: as a system case, with a window covering the desktop already, at a mark,
 * when the first number given is not nought, and with the game's colours under the handle
 * given. The answer's number is one when a backdrop other than the mark is pointed to,
 * plus two when popups open over it, plus four when its window draws with the game's
 * colours. The window the system makes is the answer. */
#define OPEN_BACKDROP_MARK 0x10607a00
extern void OpenBackdrop(void);

static void run_OpenBackdrop_cases(void)
{
    while (read_system_case()) {
        g_backdrop_win = given.numbers[0] != 0 ? (EventWin *)OPEN_BACKDROP_MARK : 0;
        g_popup_owner = (EventWin *)POPUP_PARENT_MARK;
        g_game_palette.hpal = given.handle;
        OpenBackdrop();
        if (g_backdrop_win == (EventWin *)OPEN_BACKDROP_MARK) {
            write_system_answer(2 * (g_popup_owner == g_backdrop_win));
            continue;
        }
        write_system_answer((g_backdrop_win != 0) + 2 * (g_popup_owner == g_backdrop_win)
                            + 4 * (g_backdrop_win->ctable == (void *)&g_game_palette));
    }
}

/* ColChild_InitCWin_style_ncparent: a child window, every byte of it untouched but for
 * its dialog part's window and its drawing port's width, is made with the preferences
 * holding their pattern, the first PLACED_WINDOWS placements for the windows given.
 * case:   the dialog part's window, the main window's and the parent's (32-bit each);
 *         whether a parent is given (one byte); the title in TITLE_BYTES bytes ended by a
 *         zero byte; the number the placement is kept under, the place and the inside's
 *         size, and the style (16-bit each); whether the placement is kept and whether the
 *         window has no button that makes it small (one byte each); the drawing port's
 *         width, and how many placements are in use and the windows of the first
 *         PLACED_WINDOWS (16-bit each); the four edges of the parent's size, and the
 *         picture's width and height (16-bit each); what the system answers (32-bit)
 * answer: the preferences' bytes; the child's number, whether it is kept and has no button
 *         (16-bit, one byte each), its message timer and queue (16-bit each), its title in
 *         0x80 bytes, its tile size and inside (16-bit each); whether it lays itself out,
 *         answers moving, answers resizing and has its button answer a click with the
 *         child's routines (one byte each); its window and style (32-bit, 16-bit), whether
 *         it draws with the game's colours and has its button first among its controls (one
 *         byte each); the button's kind, id and handle (16-bit each), whether it is in the
 *         child (one byte) and its area (16-bit each); how many calls were made on the
 *         system (one byte) and the calls */
extern void ColChild_InitCWin_style_nc(ColChild *o, char *title, int which, int x, int y, int w,
                                       int h, int style, char save, char noclose);
extern void ColChild_InitCWin_nc_parent(ColChild *o, char *title, int which, int x, int y, int w,
                                        int h, int save, int noclose, void *parent);
extern void ColChild_InitCWin_style_ncparent(ColChild *o, char *title, int which, int x, int y,
                                             int w, int h, int style, char save, char noclose,
                                             void *parent);
extern void ColChild_InitCWin(ColChild *o, char *title, int which, int x, int y, int w, int h,
                              char save);
extern void ColChild_InitCWin_nc(ColChild *o, char *title, int which, int x, int y, int w, int h,
                                 int save, int noclose);
extern void ColChild_InitCWin_style(ColChild *o, char *title, int which, int x, int y, int w,
                                    int h, int style, int save);
#define CHILD_GAME_PALETTE 0x0b21

static struct {
    far_ref window;
    far_ref main_window;
    far_ref parent_window;
    signed char has_parent;
    char title[TITLE_BYTES];
    i16 which;
    i16 place[4];
    i16 style;
    signed char save;
    signed char noclose;
    i16 port_width;
    i16 count;
    i16 placed[PLACED_WINDOWS];
    i16 parent_size[4];
    i16 picture[2];
    far_ref answer;
} __attribute__((packed)) child_given;

typedef void (*child_maker)(ColChild *child, Screen *parent);

static void make_with_style_and_parent(ColChild *child, Screen *parent)
{
    ColChild_InitCWin_style_ncparent(child, child_given.title, child_given.which,
                                     child_given.place[0], child_given.place[1],
                                     child_given.place[2], child_given.place[3],
                                     child_given.style, child_given.save, child_given.noclose,
                                     parent);
}

static void make_with_style(ColChild *child, Screen *parent)
{
    (void)parent;
    ColChild_InitCWin_style_nc(child, child_given.title, child_given.which,
                               child_given.place[0], child_given.place[1],
                               child_given.place[2], child_given.place[3], child_given.style,
                               child_given.save, child_given.noclose);
}

static void make_with_parent(ColChild *child, Screen *parent)
{
    ColChild_InitCWin_nc_parent(child, child_given.title, child_given.which,
                                child_given.place[0], child_given.place[1],
                                child_given.place[2], child_given.place[3], child_given.save,
                                child_given.noclose, parent);
}

static void make_plainly(ColChild *child, Screen *parent)
{
    (void)parent;
    ColChild_InitCWin(child, child_given.title, child_given.which, child_given.place[0],
                      child_given.place[1], child_given.place[2], child_given.place[3],
                      child_given.save);
}

static void make_without_style(ColChild *child, Screen *parent)
{
    (void)parent;
    ColChild_InitCWin_nc(child, child_given.title, child_given.which, child_given.place[0],
                         child_given.place[1], child_given.place[2], child_given.place[3],
                         child_given.save, child_given.noclose);
}

static void make_with_button(ColChild *child, Screen *parent)
{
    (void)parent;
    ColChild_InitCWin_style(child, child_given.title, child_given.which, child_given.place[0],
                            child_given.place[1], child_given.place[2], child_given.place[3],
                            child_given.style, child_given.save);
}

static void run_child_making_cases(child_maker make)
{
    static char child_bytes[SCREEN_OBJECT_BYTES];
    static Screen parent;
    ColChild *child = (ColChild *)child_bytes;
    DialogWin *dialog = (DialogWin *)(child_bytes + PORT_DIALOG_BASE);
    EventTable *table = (EventTable *)(child_bytes + PORT_DIALOG_BASE + PORT_SCREEN_DSIZE);
    DlgControl *button = (DlgControl *)&child->btn;
    int entry;

    game_window_initialised = child_bytes;
    object_initialised = dialog;
    while (read_exactly(&child_given, sizeof child_given)) {
        fill_with_pattern(&g_prefs_root, sizeof g_prefs_root, PREFS_SALT);
        g_prefs_root.count = child_given.count;
        for (entry = 0; entry < MOST_PLACEMENTS; entry++)
            g_prefs_root.windows[entry].id =
                entry < PLACED_WINDOWS ? child_given.placed[entry] : UNPLACED_WINDOW + entry;
        __builtin_memset(child_bytes, UNTOUCHED_BYTE, sizeof child_bytes);
        dialog->win = (void *)child_given.window;
        dialog->first_ctl = 0;
        ((GRPort *)child_bytes)->w = child_given.port_width;
        g_game_palette.hpal = CHILD_GAME_PALETTE;
        fill_with_pattern(&g_main_win, sizeof g_main_win, 47);
        ((Screen *)&g_main_win)->win = (void *)child_given.main_window;
        __builtin_memset(&parent, UNTOUCHED_BYTE, sizeof parent);
        parent.win = (void *)child_given.parent_window;
        __builtin_memcpy(given.desktop, child_given.parent_size, sizeof given.desktop);
        picture_given.width = child_given.picture[0];
        picture_given.height = child_given.picture[1];
        given.system_answer = child_given.answer;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        make(child, child_given.has_parent ? &parent : 0);
        write_exactly(&g_prefs_root, sizeof g_prefs_root);
        write_i16(child->which);
        write_exactly(&child->save_flag, 1);
        write_exactly(&child->noclose, 1);
        write_i16(child->msg_timer);
        write_i16(child->queued);
        write_exactly(child->title, sizeof child->title);
        write_i16(child->tile_w);
        write_i16(child->tile_h);
        write_exactly(&child->rect, sizeof child->rect);
        write_flag(((GameWin *)child)->relayout == (void *)ColChild_DrawAll);
        write_flag(table->on_move == (void *)ColChild_OnMove);
        write_flag(table->on_size == (void *)ColChild_OnSize);
        write_flag(((SImageButton *)child->btn)->on_click == (intptr_t)ColChild_MinButton);
        write_exactly(&dialog->win, sizeof(far_ref));
        write_i16(dialog->style);
        write_flag(dialog->ctable == (void *)&g_game_palette);
        write_flag(dialog->first_ctl == button);
        write_i16(button->kind);
        write_i16(button->id);
        write_i16(button->hwnd);
        write_flag(button->win == (void *)dialog);
        write_exactly(&button->rect, sizeof button->rect);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    game_window_initialised = 0;
    object_initialised = &initialised_screen;
}

/* PediaWin_Init: the encyclopedia's window, every byte of it untouched but for its window,
 * its drawing port's width, its list's port's surface, which is PEDIA_LIST_SURFACE, and an
 * empty chain of controls.
 * case:   the window, the main window's and the parent's window (32-bit each); whether
 *         the window is opened to be answered first (one byte); the drawing port's width
 *         (16-bit); the drawing colour (one byte); the desktop's edges and the pictures'
 *         width and height (16-bit each); what the system answers (32-bit)
 * answer: the window's category, kind, chosen entry, count and page (16-bit each); whether
 *         its scroll bar is made, whether it is modal and whether it is set up (one byte
 *         each); whether the keys move between its controls (one byte); its title in 0x80
 *         bytes, its placement window (16-bit) and whether it has no minimize button (one
 *         byte); which control is first in the chain and which follows the minimize button
 *         (one byte each: 1 the minimize button, 2 the close button, 0 another); the close
 *         button's kind, id and handle (16-bit each), whether it is in the window and
 *         whether a click on it reaches PediaWin_OnOKClick (one byte each), its area
 *         (16-bit each) and whether it ends the chain (one byte); how many calls were made
 *         on the system (one byte) and the calls */
#define PEDIA_LIST_SURFACE 0x0b0b0008
extern void PediaWin_Init(PediaWin *o, int flag, EventWin *parent);
extern void PediaWin_Init_default(void *o);

typedef void (*pedia_maker)(PediaWin *pedia, int modal, Screen *parent);

static void make_pedia(PediaWin *pedia, int modal, Screen *parent)
{
    PediaWin_Init(pedia, modal, (EventWin *)parent);
}

static void make_pedia_by_default(PediaWin *pedia, int modal, Screen *parent)
{
    (void)modal;
    (void)parent;
    PediaWin_Init_default(pedia);
}

static int which_control(void *control, PediaWin *pedia)
{
    if (control == (void *)((ColChild *)pedia)->btn)
        return 1;
    if (control == (void *)pedia->button)
        return 2;
    return 0;
}

static void run_pedia_making_cases(pedia_maker make)
{
    static char pedia_bytes[SCREEN_OBJECT_BYTES];
    static Screen parent;
    struct {
        far_ref window;
        far_ref main_window;
        far_ref parent_window;
        signed char modal;
        i16 port_width;
        unsigned char draw_color;
        i16 desktop[4];
        i16 picture[2];
        far_ref answer;
    } __attribute__((packed)) pedia_given;
    PediaWin *pedia = (PediaWin *)pedia_bytes;
    ColChild *child = (ColChild *)pedia_bytes;
    DialogWin *dialog = (DialogWin *)(pedia_bytes + PORT_DIALOG_BASE);
    DlgControl *minimize_button = (DlgControl *)child->btn;
    DlgControl *close_button = (DlgControl *)pedia->button;
    unsigned char chain[2];

    game_window_initialised = pedia_bytes;
    object_initialised = dialog;
    while (read_exactly(&pedia_given, sizeof pedia_given)) {
        __builtin_memset(pedia_bytes, UNTOUCHED_BYTE, sizeof pedia_bytes);
        dialog->win = (void *)pedia_given.window;
        dialog->first_ctl = 0;
        ((GRPort *)pedia_bytes)->w = pedia_given.port_width;
        ((GRPort *)pedia->port)->win = (void *)PEDIA_LIST_SURFACE;
        g_game_palette.hpal = CHILD_GAME_PALETTE;
        g_draw_color = pedia_given.draw_color;
        fill_with_pattern(&g_main_win, sizeof g_main_win, 47);
        ((Screen *)&g_main_win)->win = (void *)pedia_given.main_window;
        __builtin_memset(&parent, UNTOUCHED_BYTE, sizeof parent);
        parent.win = (void *)pedia_given.parent_window;
        __builtin_memcpy(given.desktop, pedia_given.desktop, sizeof given.desktop);
        picture_given.width = pedia_given.picture[0];
        picture_given.height = pedia_given.picture[1];
        given.system_answer = pedia_given.answer;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        make(pedia, pedia_given.modal, &parent);
        write_i16(pedia->category);
        write_i16(pedia->kind);
        write_i16(pedia->sel);
        write_i16(pedia->count);
        write_i16(pedia->page);
        write_exactly(&pedia->scrollbar_built, 1);
        write_exactly(&pedia->modal, 1);
        write_exactly(&pedia->initialised, 1);
        write_exactly(&dialog->keyboard_nav, 1);
        write_exactly(child->title, sizeof child->title);
        write_i16(child->which);
        write_exactly(&child->noclose, 1);
        chain[0] = (unsigned char)which_control(dialog->first_ctl, pedia);
        chain[1] = (unsigned char)which_control(minimize_button->next, pedia);
        write_exactly(chain, sizeof chain);
        write_i16(close_button->kind);
        write_i16(close_button->id);
        write_i16(close_button->hwnd);
        write_flag(close_button->win == (void *)dialog);
        write_flag(((SImageButton *)pedia->button)->on_click == (intptr_t)PediaWin_OnOKClick);
        write_exactly(&close_button->rect, sizeof close_button->rect);
        write_flag(close_button->next == 0);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    game_window_initialised = 0;
    object_initialised = &initialised_screen;
}

static void run_PediaWin_Init_cases(void) { run_pedia_making_cases(make_pedia); }

static void run_PediaWin_Init_default_cases(void) { run_pedia_making_cases(make_pedia_by_default); }

/* HallOfFame, and ShowHallOfFame and hall_of_fame_with_entry, which are given only the
 * entry, or nothing, of each case.
 * case:   what the system answers each call on files (32-bit); the number of the read that
 *         fails, -1 for none (16-bit), and whether it fills its bytes all the same (one
 *         byte); the file's FAME_FILE_BYTES bytes; whether an entry is
 *         given (one byte) and its FAME_ENTRY_BYTES bytes; whether the table is to be shown
 *         and whether a backdrop is open (one byte each); the main window's and the
 *         backdrop's windows (32-bit each); the font's handle and height, and the picture's
 *         width and height (16-bit each); what the system answers otherwise, which is also
 *         how many tasks the modal loop handles (32-bit)
 * answer: how many bytes were written to files (32-bit) and the first FAME_FILE_BYTES of
 *         them; the calls on files noted. Where a place was left empty with what the
 *         routine's stack held, the bytes it does not set are nought in both (B85). Then
 *         how many calls were made on the system (one byte) and the calls, each task noted
 *         with the modal window.
 * The miscellaneous words are numbered as their place, less STORED_TEXTS while past it;
 * the difficulty levels' words are FAME_DIFFICULTY_WORDS on, and the European adjectives
 * FAME_ADJECTIVES on. The independent nations' names are served as FAME_INDEPENDENT_TEXTS. */
#define FAME_ENTRY_BYTES 0x2a
#define FAME_KEPT_GAMES 5
#define FAME_FILE_BYTES (FAME_KEPT_GAMES * FAME_ENTRY_BYTES)
#define FAME_NAME_BYTES 0x18
#define FAME_NATION_AT 0x18
#define FAME_RAW_SCORE_AT 0x24
#define FAME_RATING_AT 0x26
#define FAME_RANK_AT 0x28
#define FAME_DIFFICULTY_WORDS 40
#define FAME_ADJECTIVES 50
#define FAME_INDEPENDENT_TEXTS "INDEPENDENT\0Republica\nFreeState\nUnion\nLiberty\n\0"

extern void HallOfFame(FameEntry *entry, char show);
extern void ShowHallOfFame(void);
extern void hall_of_fame_with_entry(FameEntry *entry);

typedef void (*fame_shower)(FameEntry *entry, char show);

static void show_fame_with_no_entry(FameEntry *entry, char show)
{
    (void)entry;
    (void)show;
    ShowHallOfFame();
}

static void show_fame_with_entry(FameEntry *entry, char show)
{
    (void)show;
    hall_of_fame_with_entry(entry);
}
extern void serve_named_texts(const char *texts);
extern void note_written_bytes_as(const unsigned char *bytes);
extern void fill_the_failing_read(int fills);

static void end_the_stack_window_after_the_tasks_asked(struct noted_call *note)
{
    note->long_number = where_object_is(g_modal_win);
    if (++tasks_handled != (int)given.system_answer)
        return;
    EventWin_EndModal(g_modal_win);
    g_modal_done = 1;
}

static i16 fame_number_at(const unsigned char *record, int offset)
{
    return (i16)(record[offset] | record[offset + 1] << 8);
}

/* Sets to nought what HallOfFame leaves of its stack in each place it empties. */
static void clear_what_the_stack_held(unsigned char *written)
{
    unsigned char *record;

    for (record = written; record < written + FAME_FILE_BYTES; record += FAME_ENTRY_BYTES) {
        if (record[0] != 0 || fame_number_at(record, FAME_NATION_AT) != -1
            || fame_number_at(record, FAME_RAW_SCORE_AT) != -1
            || fame_number_at(record, FAME_RATING_AT) != -1)
            continue;
        __builtin_memset(record + 1, 0, FAME_NAME_BYTES - 1);
        __builtin_memset(record + FAME_RANK_AT, 0, FAME_ENTRY_BYTES - FAME_RANK_AT);
    }
}

static void run_fame_cases(fame_shower show_fame)
{
    static EventWin backdrop;
    static unsigned char written[FAME_FILE_BYTES];
    struct {
        i32 file_answer;
        i16 failing_read;
        signed char failing_read_fills;
        unsigned char file[FAME_FILE_BYTES];
        signed char has_entry;
        unsigned char entry[FAME_ENTRY_BYTES];
        signed char show;
        signed char has_backdrop;
        far_ref main_window;
        far_ref backdrop_window;
        i16 font_handle;
        i16 font_height;
        i16 picture[2];
        far_ref answer;
    } __attribute__((packed)) fame_given;
    FameEntry entry;
    int place;
    i32 written_count;
    int is_filled;

    store_two_letter_texts();
    for (place = 0; place < (int)(sizeof g_misc_words / sizeof g_misc_words[0]); place++)
        g_misc_words[place] = (i16)(place % STORED_TEXTS);
    for (place = 0; place < 5; place++)
        g_difficulty_words[place] = (i16)(FAME_DIFFICULTY_WORDS + place);
    for (place = 0; place < 4; place++)
        g_nation_adjective[place] = (i16)(FAME_ADJECTIVES + place);
    serve_named_texts(FAME_INDEPENDENT_TEXTS);
    do_task_listener = end_the_stack_window_after_the_tasks_asked;
    adopting_a_stack_window = 1;
    while (read_exactly(&fame_given, sizeof fame_given)) {
        adopted_dialog_part = 0;
        tasks_handled = 0;
        __builtin_memcpy(&entry, fame_given.entry, sizeof entry);
        fill_with_pattern(&g_main_win, sizeof g_main_win, 47);
        ((Screen *)&g_main_win)->win = (void *)fame_given.main_window;
        fill_with_pattern(&backdrop, sizeof backdrop, 48);
        ((Screen *)&backdrop)->win = (void *)fame_given.backdrop_window;
        g_backdrop_win = fame_given.has_backdrop ? &backdrop : 0;
        g_modal_win = 0;
        g_modal_done = 0;
        g_font_small.hfont = fame_given.font_handle;
        g_font_small.height = fame_given.font_height;
        g_report_font.hfont = fame_given.font_handle + 2;
        g_report_font.height = fame_given.font_height;
        picture_given.width = fame_given.picture[0];
        picture_given.height = fame_given.picture[1];
        __builtin_memset(&given, 0, sizeof given);
        given.system_answer = fame_given.answer;
        answer_file_calls_with(fame_given.file_answer);
        serve_reads_from(fame_given.file, fame_given.failing_read);
        fill_the_failing_read(fame_given.failing_read_fills);
        __builtin_memset(written, 0, sizeof written);
        collect_writes_into(written, sizeof written);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        show_fame(fame_given.has_entry ? &entry : 0, fame_given.show);
        written_count = (i32)collected_write_count();
        collect_writes_into(0, 0);
        serve_reads_from(0, 0);
        fill_the_failing_read(0);
        is_filled = (signed char)fame_given.file_answer == 1
                    && (fame_given.failing_read != 0 || fame_given.failing_read_fills);
        if (!is_filled && written_count != 0) {
            clear_what_the_stack_held(written);
            note_written_bytes_as(written);
        }
        write_exactly(&written_count, sizeof written_count);
        write_exactly(written, sizeof written);
        write_file_calls_noted();
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    adopting_a_stack_window = 0;
    adopted_dialog_part = 0;
    do_task_listener = 0;
    serve_named_texts(0);
    g_backdrop_win = 0;
}

/* wipe_rows and DoFizzle
 * case:   the game's random numbers (32-bit); the area brought over (left, top, right,
 *         bottom), where it lands (x, y), the colour left out, how many rows at a time and
 *         the ticks waited (16-bit each); the pixels and the rows of the port brought from,
 *         then of the window's port, the window's port's surface and the window's window
 *         (32-bit each)
 * answer: the game's random numbers after (32-bit), how many calls were made on the system
 *         (one byte) and the calls.
 * Each pass of the blitter is noted with the window's port's pixels; the first row, how
 * many rows at a time and the colour left out as the numbers; the area's left and top and
 * where it lands as the edges; and as the 32-bit number a sum of the pixels and the rows
 * brought from, the rows brought onto, the width, the height and the order, each added to
 * 31 times the sum before it. */
static void add_to_the_wipe_sum(u32 *sum, u32 value) { *sum = *sum * 31 + value; }

__attribute__((weak)) void asm_wipe_rows(intptr_t src_l, intptr_t dst_l, intptr_t cols_l,
                                         intptr_t tbl_l, intptr_t src_rows_l,
                                         intptr_t dst_rows_l, int i, int w, int h, int step,
                                         int left, int top, int x, int y, int key)
{
    struct noted_call *note = note_call(WIPE_ROWS_PASS, (void *)dst_l);
    const i16 *order = (const i16 *)tbl_l;
    u32 sum = 0;
    int entry;

    (void)cols_l;
    note->numbers[0] = i;
    note->numbers[1] = step;
    note->numbers[2] = key;
    note->has_area = 1;
    note->edges[0] = left;
    note->edges[1] = top;
    note->edges[2] = x;
    note->edges[3] = y;
    add_to_the_wipe_sum(&sum, (u32)src_l);
    add_to_the_wipe_sum(&sum, (u32)src_rows_l);
    add_to_the_wipe_sum(&sum, (u32)dst_rows_l);
    add_to_the_wipe_sum(&sum, (u32)w);
    add_to_the_wipe_sum(&sum, (u32)h);
    for (entry = 0; entry < w + h; entry++)
        add_to_the_wipe_sum(&sum, (u32)(i32)order[entry]);
    note->long_number = sum;
}

static struct {
    u32 random;
    i16 area[4];
    i16 x;
    i16 y;
    i16 transparent;
    i16 rows_at_a_time;
    i16 delay;
    far_ref from_pixels;
    far_ref from_rows;
    far_ref onto_pixels;
    far_ref onto_rows;
    far_ref onto_surface;
    far_ref onto_window;
} __attribute__((packed)) wipe_given;

static void run_wipe_cases(int is_a_fizzle)
{
    static GRPort from;
    static char onto[SCREEN_OBJECT_BYTES];
    GRPort *onto_port = (GRPort *)onto;
    Screen *onto_screen = (Screen *)(onto + PORT_DIALOG_BASE);
    RECT area;

    while (read_exactly(&wipe_given, sizeof wipe_given)) {
        __builtin_memset(&from, 0, sizeof from);
        __builtin_memset(onto, 0, sizeof onto);
        from.bits = (void *)wipe_given.from_pixels;
        from.rows = (void *)wipe_given.from_rows;
        onto_port->bits = (void *)wipe_given.onto_pixels;
        onto_port->rows = (void *)wipe_given.onto_rows;
        onto_port->win = (void *)wipe_given.onto_surface;
        onto_screen->win = (void *)wipe_given.onto_window;
        set_area(&area, wipe_given.area);
        generator_state = wipe_given.random;
        __builtin_memset(&given, 0, sizeof given);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        if (is_a_fizzle)
            DoFizzle(&from, (GameWin *)onto, &area, wipe_given.x, wipe_given.y,
                     wipe_given.transparent, wipe_given.rows_at_a_time);
        else
            wipe_rows((GameWin *)&from, (GameWin *)onto, &area, wipe_given.x, wipe_given.y,
                      wipe_given.transparent, wipe_given.rows_at_a_time, wipe_given.delay);
        write_exactly(&generator_state, 4);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}
static void run_wipe_rows_cases(void) { run_wipe_cases(0); }
static void run_DoFizzle_cases(void) { run_wipe_cases(1); }

static void run_HallOfFame_cases(void) { run_fame_cases(HallOfFame); }

/* woodcut_show
 * The texts served are those of HallOfFame, then WOODCUT_TEXT. The window object the routine
 * keeps on its stack is adopted. Pictures loaded are 3 more than their number's remainder by
 * 11 wide, so that none has no width. The modal wait ends after as many tasks as the system
 * answers, the window of the loop being the adopted object's dialog part. Pictures loaded
 * into a port are as large as the desktop.
 * case:   the woodcut's number (16-bit), what the system answers and the game's random
 *         numbers (32-bit each)
 * answer: the game's random numbers after (32-bit), how many calls were made on the system
 *         (one byte) and the calls */
#define WOODCUT_TEXTS                                                                        \
    FAME_INDEPENDENT_TEXTS "WOODCUT\0THE NEW WORLD\nA\n  FIRST  COLONY \nMEETING_THE "   \
                           "NATIVES\nAB\nTHE KING DEMANDS GOLD FROM ALL\nB\nC\nD\nE\nF\nG\n"  \
                           "H\nI\nJ\nK\nL\n\0"

extern int woodcut_show(int index);

static int woodcut_picture_width(int resource) { return 3 + resource % 11; }

static void end_the_super_window_after_the_tasks_asked(struct noted_call *note)
{
    note->long_number = (far_ref)g_modal_win;
    if (++tasks_handled != (int)given.system_answer)
        return;
    EventWin_EndModal((EventWin *)(adopted_super_window + PORT_DIALOG_BASE));
    g_modal_done = 1;
}

static void run_woodcut_show_cases(void)
{
    struct {
        i16 index;
        u32 answer;
        u32 random;
    } __attribute__((packed)) woodcut_given;

    adopting_a_stack_super_window = 1;
    do_task_listener = end_the_super_window_after_the_tasks_asked;
    picture_width_of = woodcut_picture_width;
    serve_named_texts(WOODCUT_TEXTS);
    while (read_exactly(&woodcut_given, sizeof woodcut_given)) {
        adopted_super_window = 0;
        tasks_handled = 0;
        g_modal_win = 0;
        g_modal_done = 0;
        __builtin_memset(&given, 0, sizeof given);
        given.system_answer = woodcut_given.answer;
        given.desktop[2] = 640;
        given.desktop[3] = 480;
        picture_given.width = 640;
        picture_given.height = 480;
        generator_state = woodcut_given.random;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        woodcut_show(woodcut_given.index);
        write_exactly(&generator_state, 4);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    serve_named_texts(0);
    picture_width_of = 0;
    do_task_listener = 0;
    adopting_a_stack_super_window = 0;
    adopted_super_window = 0;
}
/* woodcut
 * As for woodcut_show, with the game's music and the notes of the woodcuts shown set from the
 * case. The game's disc is in the drive, and the game is neither tried out nor independent.
 * case:   the woodcut's number (16-bit), the byte of the game before the notes of the
 *         woodcuts shown, where a woodcut numbered nought would be noted, and the notes of
 *         the first sixteen woodcuts (three bytes), what the system answers, the game's random numbers and the tick count
 *         the clock reports (32-bit each); whether tunes and the music of events are played, whether a change of tune was
 *         asked for, the tracks the player counts, the tune asked for, the tune playing, the
 *         mood and the mood before (16-bit each)
 * answer: the byte before the notes and the notes, whether a change of tune is still asked for, the
 *         notes of the game's disc and of another disc, the tune asked for, the tune playing,
 *         the mood and the mood before, how many calls were made on the players of the disc
 *         and of sounds, how many tracks were played and the last of them (16-bit each); the
 *         game's random numbers after (32-bit), how many calls were made on the system (one
 *         byte) and the calls */
extern int woodcut(int index);
extern int g_sound_event_music;
extern int g_sound_effects;
extern int g_music_change;
extern int g_pending_track;
extern int g_cur_track;
extern int g_prev_group;
extern char g_debug_mode;
extern i16 disc_tracks;
extern i16 player_calls_made;

static void run_woodcut_cases(void)
{
    struct {
        i16 index;
        unsigned char shown[3];
        u32 answer;
        u32 random;
        i32 ticks;
        i16 music;
        i16 event_music;
        i16 change;
        i16 tracks;
        i16 pending;
        i16 playing;
        i16 mood;
        i16 mood_before;
    } __attribute__((packed)) woodcut_given;

    adopting_a_stack_super_window = 1;
    do_task_listener = end_the_super_window_after_the_tasks_asked;
    picture_width_of = woodcut_picture_width;
    serve_named_texts(WOODCUT_TEXTS);
    while (read_exactly(&woodcut_given, sizeof woodcut_given)) {
        adopted_super_window = 0;
        tasks_handled = 0;
        g_modal_win = 0;
        g_modal_done = 0;
        __builtin_memset(&given, 0, sizeof given);
        given.system_answer = woodcut_given.answer;
        given.desktop[2] = 640;
        given.desktop[3] = 480;
        picture_given.width = 640;
        picture_given.height = 480;
        generator_state = woodcut_given.random;
        ticks_to_report = woodcut_given.ticks;
        __builtin_memcpy(g_game.woodcuts_seen - 1, woodcut_given.shown, 3);
        g_game.game_flags = 0;
        g_debug_mode = 0;
        g_sound_music = woodcut_given.music;
        g_sound_event_music = woodcut_given.event_music;
        g_sound_effects = 0;
        g_music_change = woodcut_given.change;
        g_cd_is_game_disc = 1;
        g_cd_wrong_disc = 0;
        disc_tracks = woodcut_given.tracks;
        g_pending_track = woodcut_given.pending;
        g_cur_track = woodcut_given.playing;
        g_mood = woodcut_given.mood;
        g_next_mood = 0;
        g_prev_group = woodcut_given.mood_before;
        player_calls_made = 0;
        tracks_played = 0;
        last_track_played = 0;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        woodcut(woodcut_given.index);
        write_exactly(g_game.woodcuts_seen - 1, 3);
        write_i16(g_music_change);
        write_i16(g_cd_is_game_disc);
        write_i16(g_cd_wrong_disc);
        write_i16(g_pending_track);
        write_i16(g_cur_track);
        write_i16(g_mood);
        write_i16(g_prev_group);
        write_i16(player_calls_made);
        write_i16(tracks_played);
        write_i16(last_track_played);
        write_exactly(&generator_state, 4);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    serve_named_texts(0);
    picture_width_of = 0;
    do_task_listener = 0;
    adopting_a_stack_super_window = 0;
    adopted_super_window = 0;
}
/* show_fathers, ShowFloor
 * The window object the routine keeps on its stack is adopted, and the modal wait ends after
 * as many tasks as the system answers, as for woodcut_show. A portrait is as wide and as high
 * as father_portrait_width and father_portrait_height give for its picture; the seat numbered
 * i is at (24 * i, 40 + 12 * i). A port the system makes over a width and a height is given
 * the rows SIZED_PORT_ROWS.
 * case:   the nation and the new father (16-bit each), the nation's notes of its fathers
 *         (four bytes), the father in each seat (25 bytes), what the system answers and the
 *         game's random numbers (32-bit each)
 * answer: the nation's notes of its fathers afterwards (four bytes), the game's random
 *         numbers after (32-bit), how many calls were made on the system (one byte) and the
 *         calls */
#define FATHER_SEATS 25
#define FATHER_NOTE_BYTES 4

extern void show_fathers(int nation, int father);
extern void ShowFloor(void);
extern int g_congress_nation;

/* ShowFloor shows the hall of the nation the report is about, which is the case's nation; the
 * case's new father is not read. */
static void show_floor_of_the_nation(int nation, int unread_father)
{
    (void)unread_father;
    g_congress_nation = nation;
    ShowFloor();
}

static int father_portrait_width(int resource) { return 20 + resource % 7; }
static int father_portrait_height(int resource) { return 30 + resource % 5; }

static void run_congress_cases(void (*show)(int nation, int father))
{
    struct {
        i16 nation;
        i16 father;
        unsigned char fathers_noted[FATHER_NOTE_BYTES];
        unsigned char seated[FATHER_SEATS];
        u32 answer;
        u32 random;
    } __attribute__((packed)) fathers_given;
    int seat;

    adopting_a_stack_super_window = 1;
    do_task_listener = end_the_super_window_after_the_tasks_asked;
    picture_width_of = father_portrait_width;
    picture_height_of = father_portrait_height;
    copy_to_port_listener = note_copy_to_port;
    made_ports_get_rows = 1;
    for (seat = 0; seat < FATHER_SEATS; seat++) {
        g_father_x[seat] = 24 * seat;
        g_father_y[seat] = 40 + 12 * seat;
    }
    while (read_exactly(&fathers_given, sizeof fathers_given)) {
        adopted_super_window = 0;
        tasks_handled = 0;
        g_modal_win = 0;
        g_modal_done = 0;
        __builtin_memset(&given, 0, sizeof given);
        given.system_answer = fathers_given.answer;
        given.desktop[2] = 640;
        given.desktop[3] = 480;
        picture_given.width = 640;
        picture_given.height = 480;
        generator_state = fathers_given.random;
        __builtin_memcpy(g_nations[fathers_given.nation].father_bits, fathers_given.fathers_noted,
                         FATHER_NOTE_BYTES);
        __builtin_memcpy(g_father_order, fathers_given.seated, FATHER_SEATS);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        show(fathers_given.nation, fathers_given.father);
        write_exactly(g_nations[fathers_given.nation].father_bits, FATHER_NOTE_BYTES);
        write_exactly(&generator_state, 4);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    made_ports_get_rows = 0;
    copy_to_port_listener = 0;
    picture_height_of = 0;
    picture_width_of = 0;
    do_task_listener = 0;
    adopting_a_stack_super_window = 0;
    adopted_super_window = 0;
}
static void run_show_fathers_cases(void) { run_congress_cases(show_fathers); }
static void run_ShowFloor_cases(void) { run_congress_cases(show_floor_of_the_nation); }

/* show_ship
 * Two pages of the opening shown one after the other, the opening's window made as the
 * program makes it when it starts. The texts are served as below; difficulty level d is
 * named by text SHIP_DIFFICULTY_WORDS + d, and nation n's home port and country by texts
 * SHIP_HOME_PORTS + n and SHIP_COUNTRIES + n; nation n's leader is "Leader" and the letter
 * n from A. The main window and the backdrop are as for KingRoom. Pictures loaded into a
 * port are as large as the desktop, and the calls are noted from the case's first noted
 * call on.
 * case:   the two pages, the player's nation (16-bit each), the difficulty level, whether a
 *         backdrop is open (a byte each), the main window and the backdrop's window, the
 *         game's random numbers (32-bit each) and the first call noted (16-bit)
 * answer: the game's random numbers after (32-bit), which handlers send the opening away
 *         (16-bit: the opening window's key and press of the left button, the backdrop's
 *         left and right click and key after), how many calls were noted (one byte) and the
 *         calls */
#define SHIP_TEXTS                                                                           \
    "BUILD1\0The credits\n\0"                                                                \
    "BUILD2\0You are\nunread\n\0"                                                            \
    "BUILD3\0Sailing from\nfor riches\n\0"                                                   \
    "BUILD4\0By order of\nthe crown\n, go\n\0"                                               \
    "BUILD5\0A plain page\n\0"                                                               \
    "BUILD6\0Another page\n\0"                                                               \
    "BUILD7\0For the glory of\n\0"                                                           \
    "BUILD8\0Page eight\n\0"                                                                 \
    "BUILD9\0Page nine\nunread\n\0"                                                          \
    "BUILD10\0The last page\n\0"                                                             \
    "\0"
#define SHIP_DIFFICULTY_WORDS 30
#define SHIP_HOME_PORTS 40
#define SHIP_COUNTRIES 50
#define SHIP_FONT 0x71

extern void show_ship(int page);
extern void opening_dismiss_1040_7d80(void);
extern void opening_dismiss_1040_7d94(void);
extern void make_opening_window(void *window) __asm__("_ZN7GameWinC1Ev");

__attribute__((weak)) GameWin g_opening_win;

/* The runtime's colour table entry set, noted with its colour; not the game's palette
 * shows in the 32-bit number's upper half. */
__attribute__((weak)) void CTable_Set(CTable *table, int index, unsigned char red,
                                      unsigned char green, unsigned char blue)
{
    struct noted_call *note = note_call(SET_GAME_PALETTE_COLOR, 0);

    note->numbers[0] = index;
    note->numbers[1] = red;
    note->numbers[2] = green;
    note->long_number = blue | (table != &g_game_palette) << 16;
}

static i16 opening_dismissals(void)
{
    EventTable *opening = (EventTable *)((char *)&g_opening_win + PORT_EVENT_TABLE);
    EventTable *backdrop;
    i16 dismissals = (i16)((opening->on_keydown == (void *)opening_dismiss_1040_7d80)
                           | (opening->on_lbutton_down == (void *)opening_dismiss_1040_7d94) << 1);

    if (g_backdrop_win == 0)
        return dismissals;
    backdrop = (EventTable *)((char *)g_backdrop_win + PORT_SCREEN_DSIZE);
    return (i16)(dismissals | (backdrop->on_lclick == (void *)opening_dismiss_1040_7d94) << 2
                 | (backdrop->on_rclick == (void *)opening_dismiss_1040_7d94) << 3
                 | (backdrop->on_keydown_after == (void *)opening_dismiss_1040_7d80) << 4);
}

/* The opening's player, the windows it opens over, and the game's random numbers. */
struct opening_given {
    i16 nation;
    unsigned char difficulty;
    signed char has_backdrop;
    far_ref main_window;
    far_ref backdrop_window;
    u32 random;
    i16 first_call;
} __attribute__((packed));

static void start_the_opening_runner(void)
{
    int entry;

    store_two_letter_texts();
    for (entry = 0; entry < 5; entry++)
        g_difficulty_words[entry] = (i16)(SHIP_DIFFICULTY_WORDS + entry);
    for (entry = 0; entry < 4; entry++) {
        g_nation_name_word[entry] = (i16)(SHIP_HOME_PORTS + entry);
        g_nation_name[entry] = (i16)(SHIP_COUNTRIES + entry);
        __builtin_memset(&g_nation_text[entry], 0, sizeof g_nation_text[entry]);
        __builtin_memcpy(g_nation_text[entry].leader, "LeaderA", 8);
        g_nation_text[entry].leader[6] = (char)('A' + entry);
    }
    g_font_small.hfont = SHIP_FONT;
    serve_named_texts(SHIP_TEXTS);
    picture_width_of = 0;
    made_ports_get_rows = 1;
    copy_to_port_listener = note_copy_to_port;
    noting_a_stretch = 1;
}

static void set_up_the_opening(const struct opening_given *opening)
{
    static EventWin backdrop;

    fill_with_pattern(&g_main_win, sizeof g_main_win, 47);
    ((Screen *)&g_main_win)->win = (void *)opening->main_window;
    fill_with_pattern(&backdrop, sizeof backdrop, 48);
    ((Screen *)&backdrop)->win = (void *)opening->backdrop_window;
    g_backdrop_win = opening->has_backdrop ? &backdrop : 0;
    __builtin_memset(&g_opening_win, 0, sizeof g_opening_win);
    make_opening_window(&g_opening_win);
    g_game.player_nation = opening->nation;
    g_game.difficulty = opening->difficulty;
    generator_state = opening->random;
    __builtin_memset(&given, 0, sizeof given);
    given.desktop[2] = 640;
    given.desktop[3] = 480;
    picture_given.width = 640;
    picture_given.height = 480;
    first_call_noted = opening->first_call;
    calls_passed_over = 0;
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
}

static void write_the_opening_answer(void)
{
    i16 dismissals = opening_dismissals();

    write_exactly(&generator_state, 4);
    write_exactly(&dismissals, 2);
    write_exactly(&calls_made, 1);
    write_exactly(noted, sizeof noted);
}

static void finish_the_opening_runner(void)
{
    noting_a_stretch = 0;
    copy_to_port_listener = 0;
    made_ports_get_rows = 0;
    serve_named_texts(0);
    g_backdrop_win = 0;
}

static void run_show_ship_cases(void)
{
    struct {
        i16 pages[2];
        struct opening_given opening;
    } __attribute__((packed)) ship_given;

    start_the_opening_runner();
    while (read_exactly(&ship_given, sizeof ship_given)) {
        set_up_the_opening(&ship_given.opening);
        show_ship(ship_given.pages[0]);
        show_ship(ship_given.pages[1]);
        write_the_opening_answer();
    }
    finish_the_opening_runner();
}

/* bloop
 * On a sites plane of the pattern's bytes, the opening's pages not due, so that build_check
 * only lets the system handle its events, and closes the opening's window where it is asked
 * to and the player has sent the opening away.
 * case:   the map's width and height, the column and the row, whether the player has sent
 *         the opening away (16-bit each)
 * answer: the sites plane's bytes, how many calls were made on the system (one byte) and
 *         the calls */
#define SITES_BYTES 4176
#define SITES_HANDLE 9
#define SITES_PATTERN_SALT 91

extern void bloop(int x, int y);

static unsigned char sites_plane[SITES_BYTES];

static void set_up_the_sites_plane(i16 width, i16 height, i16 sent_away)
{
    fill_with_pattern(sites_plane, sizeof sites_plane, SITES_PATTERN_SALT);
    memory_by_handle[SITES_HANDLE] = sites_plane;
    g_plane3_handle = SITES_HANDLE;
    g_map_size.w = width;
    g_map_size.h = height;
    g_tick_done = 0;
    g_tick_index = 0;
    g_tick_last = 0;
    g_opening_dismissed = sent_away;
    ticks_to_report = 0;
    __builtin_memset(&given, 0, sizeof given);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
}

static void write_the_sites_plane_and_the_calls(void)
{
    write_exactly(sites_plane, sizeof sites_plane);
    write_exactly(&calls_made, 1);
    write_exactly(noted, sizeof noted);
}

static void run_bloop_cases(void)
{
    i16 bloop_given[5];

    while (read_exactly(bloop_given, sizeof bloop_given)) {
        set_up_the_sites_plane(bloop_given[0], bloop_given[1], bloop_given[4]);
        bloop(bloop_given[2], bloop_given[3]);
        write_the_sites_plane_and_the_calls();
    }
}

/* island, blob, blob2
 * On a sites plane as for bloop, the compass's steps, the brush bounds and the generator
 * given; the routine walks from a square.
 * case:   as for bloop, then the brush bounds' west, east, north and south edges and the
 *         generator's seed (16-bit each)
 * answer: as for bloop, then the generator's state (32-bit) */
extern void island(int x, int y);
extern void blob(int x, int y);
extern void blob2(int x, int y);

static void run_brush_cases(void (*brush)(int x, int y))
{
    i16 brush_given[10];

    while (read_exactly(brush_given, sizeof brush_given)) {
        set_up_the_sites_plane(brush_given[0], brush_given[1], brush_given[4]);
        __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
        __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
        g_x_lo = (signed char)brush_given[5];
        g_x_hi = (signed char)brush_given[6];
        g_y_lo = (signed char)brush_given[7];
        g_y_hi = (signed char)brush_given[8];
        generator_state = (u16)brush_given[9];
        brush(brush_given[2], brush_given[3]);
        write_the_sites_plane_and_the_calls();
        write_generator_state();
    }
}

static void run_island_cases(void)
{
    run_brush_cases(island);
}

static void run_blob_cases(void)
{
    run_brush_cases(blob);
}

static void run_blob2_cases(void)
{
    run_brush_cases(blob2);
}

/* do_rivers
 * On a terrain plane given and a sites plane of the pattern's bytes, the compass's, the
 * sides' and the colony ring's steps, the world options and the generator given, the
 * opening's pages not due.
 * case:   the map's width and height, how many bytes of each plane are in use, the four
 *         world options, the generator's seed, whether the player has sent the opening away
 *         (16-bit each), then the terrain plane's bytes
 * answer: the terrain plane's bytes, then as for island */
#define TERRAIN_HANDLE 12
#define RING_STEPS 21

extern void do_rivers(void);

static unsigned char terrain_plane[SITES_BYTES];
static const signed char ring_columns[RING_STEPS] = {0, 1, 1, 1, 0, -1, -1, -1, 0, 2, 2,
                                                     2, 0, -2, -2, -2, -1, 1, 1, -1, 0};
static const signed char ring_rows[RING_STEPS] = {-1, -1, 0, 1, 1, 1, 0, -1, -2, -1, 0,
                                                  1, 2, 1, 0, -1, -2, -2, 2, 2, 0};

static void run_do_rivers_cases(void)
{
    struct {
        i16 width;
        i16 height;
        u16 map_bytes;
        i16 world_options[4];
        u16 seed;
        i16 sent_away;
    } rivers_given;
    int option;

    while (read_exactly(&rivers_given, sizeof rivers_given)) {
        read_exactly(terrain_plane, sizeof terrain_plane);
        set_up_the_sites_plane(rivers_given.width, rivers_given.height, rivers_given.sent_away);
        g_plane3 = sites_plane;
        memory_by_handle[TERRAIN_HANDLE] = terrain_plane;
        g_plane0_handle = TERRAIN_HANDLE;
        g_plane0 = terrain_plane;
        g_map_bytes = rivers_given.map_bytes;
        __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
        __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
        __builtin_memcpy(g_ortho_dx, side_columns, SIDE_STEPS);
        __builtin_memcpy(g_ortho_dy, side_rows, SIDE_STEPS);
        __builtin_memcpy(g_ring_dx, ring_columns, RING_STEPS);
        __builtin_memcpy(g_ring_dy, ring_rows, RING_STEPS);
        for (option = 0; option < 4; option++)
            g_world_opt[option] = rivers_given.world_options[option];
        generator_state = rivers_given.seed;
        do_rivers();
        write_exactly(terrain_plane, sizeof terrain_plane);
        write_the_sites_plane_and_the_calls();
        write_generator_state();
    }
}

/* map_analysis
 * On the four planes given, the compass's and the colony ring's steps, the terrain's
 * resources, the resources' and the terrain's values given, the opening's pages not due.
 * case:   the map's width and height, the scenery seed, whether the player has sent the
 *         opening away, the resource of each kind of terrain (16-bit each), the value of
 *         each resource, the terrain table's bytes, then the terrain, feature, continent and
 *         site planes' bytes
 * answer: as for bloop, then the ocean square water_access last noted (16-bit each) */
#define FEATURES_HANDLE 13
#define CONTINENTS_HANDLE 14
#define TERRAIN_KINDS_WITH_RESOURCES 32
#define RESOURCE_VALUES 14
#define TERRAIN_TABLE_BYTES (29 * 16)

extern void map_analysis(void);

static unsigned char features_plane[SITES_BYTES];
static unsigned char continents_plane[SITES_BYTES];

static void run_map_analysis_cases(void)
{
    struct {
        i16 width;
        i16 height;
        i16 scenery_seed;
        i16 sent_away;
        i16 terrain_resources[TERRAIN_KINDS_WITH_RESOURCES];
        unsigned char resource_values[RESOURCE_VALUES];
        unsigned char terrain_table[TERRAIN_TABLE_BYTES];
    } analysis_given;
    int kind;

    while (read_exactly(&analysis_given, sizeof analysis_given)) {
        set_up_the_sites_plane(analysis_given.width, analysis_given.height,
                               analysis_given.sent_away);
        read_exactly(terrain_plane, sizeof terrain_plane);
        read_exactly(features_plane, sizeof features_plane);
        read_exactly(continents_plane, sizeof continents_plane);
        read_exactly(sites_plane, sizeof sites_plane);
        memory_by_handle[TERRAIN_HANDLE] = terrain_plane;
        memory_by_handle[FEATURES_HANDLE] = features_plane;
        memory_by_handle[CONTINENTS_HANDLE] = continents_plane;
        g_plane0_handle = TERRAIN_HANDLE;
        g_plane1_handle = FEATURES_HANDLE;
        g_plane2_handle = CONTINENTS_HANDLE;
        g_plane0 = terrain_plane;
        g_plane1 = features_plane;
        g_plane2 = continents_plane;
        g_plane3 = sites_plane;
        __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
        __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
        __builtin_memcpy(g_ring_dx, ring_columns, RING_STEPS);
        __builtin_memcpy(g_ring_dy, ring_rows, RING_STEPS);
        g_scenery_seed = analysis_given.scenery_seed;
        for (kind = 0; kind < TERRAIN_KINDS_WITH_RESOURCES; kind++)
            g_terrain_bonus[kind] = analysis_given.terrain_resources[kind];
        __builtin_memcpy(g_resource_value, analysis_given.resource_values, RESOURCE_VALUES);
        __builtin_memcpy(g_terrain_rows, analysis_given.terrain_table, TERRAIN_TABLE_BYTES);
        g_ocean_x = 0;
        g_ocean_y = 0;
        map_analysis();
        write_the_sites_plane_and_the_calls();
        write_exactly(&g_ocean_x, 2);
        write_exactly(&g_ocean_y, 2);
    }
}

/* map_find_continents
 * On the terrain plane given and continent and site planes of the pattern's bytes, the
 * opening's pages not due.
 * case:   the map's width and height, whether the player has sent the opening away (16-bit
 *         each), then the terrain plane's bytes
 * answer: the routine's answer, the sizes of the first sixteen regions (16-bit each), the
 *         continent plane's bytes, then as for bloop */
/* The handle heap.c's stand-in for MSAllocateHandle gives. */
#define REGION_COUNTS_HANDLE 5
#define REGION_COUNTS_BYTES 0x4000

extern int map_find_continents(void);

static unsigned char region_counts[REGION_COUNTS_BYTES];
/* What plane_buffer.c's stand-in for MSBlockSize answers. */
extern long bytes_the_system_reports;

static void run_map_find_continents_cases(void)
{
    i16 continents_given[3];
    i16 answer;

    while (read_exactly(continents_given, sizeof continents_given)) {
        set_up_the_sites_plane(continents_given[0], continents_given[1], continents_given[2]);
        read_exactly(terrain_plane, sizeof terrain_plane);
        fill_with_pattern(continents_plane, sizeof continents_plane, SITES_PATTERN_SALT + 1);
        fill_with_pattern(region_counts, sizeof region_counts, SITES_PATTERN_SALT + 2);
        memory_by_handle[REGION_COUNTS_HANDLE] = region_counts;
        memory_by_handle[TERRAIN_HANDLE] = terrain_plane;
        memory_by_handle[CONTINENTS_HANDLE] = continents_plane;
        g_plane0_handle = TERRAIN_HANDLE;
        g_plane2_handle = CONTINENTS_HANDLE;
        g_plane0 = terrain_plane;
        g_plane2 = continents_plane;
        g_plane3 = sites_plane;
        bytes_the_system_reports = SITES_BYTES;
        answer = (i16)map_find_continents();
        write_exactly(&answer, 2);
        write_exactly(g_region_size, sizeof g_region_size);
        write_exactly(continents_plane, sizeof continents_plane);
        write_the_sites_plane_and_the_calls();
    }
}

/* elevate
 * As for island, on the feature plane given, the second world option and the land count
 * given.
 * case:   as for island, then whether to pick land, the second world option and the land
 *         count (16-bit each), then the feature plane's bytes
 * answer: the feature plane's bytes, the land count (16-bit), then as for island */
#define ELEVATE_FEATURES_HANDLE 13

extern void elevate(int pick_land);

static void run_elevate_cases(void)
{
    i16 elevate_given[13];

    while (read_exactly(elevate_given, sizeof elevate_given)) {
        read_exactly(features_plane, sizeof features_plane);
        set_up_the_sites_plane(elevate_given[0], elevate_given[1], elevate_given[4]);
        memory_by_handle[ELEVATE_FEATURES_HANDLE] = features_plane;
        g_plane1_handle = ELEVATE_FEATURES_HANDLE;
        g_plane1 = features_plane;
        g_plane3 = sites_plane;
        bytes_the_system_reports = SITES_BYTES;
        __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
        __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
        g_x_lo = (signed char)elevate_given[5];
        g_x_hi = (signed char)elevate_given[6];
        g_y_lo = (signed char)elevate_given[7];
        g_y_hi = (signed char)elevate_given[8];
        generator_state = (u16)elevate_given[9];
        g_world_opt[1] = elevate_given[11];
        g_land_count = elevate_given[12];
        elevate(elevate_given[10]);
        write_exactly(features_plane, sizeof features_plane);
        write_exactly(&g_land_count, 2);
        write_the_sites_plane_and_the_calls();
        write_generator_state();
    }
}

/* build_map
 * On a terrain plane given, feature, continent and site planes of the pattern's bytes, the
 * compass's, the sides' and the colony ring's steps, the world options, the generator, the
 * player's nation and the terrain's resources given, the opening's pages not due. The
 * original leaves the chances of the first scattered point unset where it is a mountain
 * (B95); the port takes them as nought, and the stack is cleared before the call so that
 * the original finds nought there too.
 * case:   the map's width and height, how many bytes of each plane are in use, the four
 *         world options, the generator's seed, whether the player has sent the opening
 *         away, the player's nation, whether the map was loaded, the resource of each kind
 *         of terrain (16-bit each), then the terrain plane's bytes
 * answer: the terrain, feature and continent planes' bytes, the land count, the scenery
 *         seed, the sizes of the first sixteen regions (16-bit each), the brush bounds'
 *         west, east, north and south edges, each European power's starting column and row
 *         (8-bit each), then as for island */
#define BUILD_MAP_TERRAIN_KINDS 29
#define CLEARED_STACK_BYTES 0x4000

extern void build_map(int loaded);

static void __attribute__((noinline)) clear_the_stack_below(void)
{
    volatile unsigned char cleared[CLEARED_STACK_BYTES];
    int position;

    for (position = 0; position < CLEARED_STACK_BYTES; position++)
        cleared[position] = 0;
}

static void run_build_map_cases(void)
{
    struct {
        i16 width;
        i16 height;
        u16 map_bytes;
        i16 world_options[4];
        u16 seed;
        i16 sent_away;
        i16 player_nation;
        i16 loaded;
        i16 terrain_resources[BUILD_MAP_TERRAIN_KINDS];
    } map_given;
    signed char bounds[4];
    int option;
    int nation;

    while (read_exactly(&map_given, sizeof map_given)) {
        read_exactly(terrain_plane, sizeof terrain_plane);
        set_up_the_sites_plane(map_given.width, map_given.height, map_given.sent_away);
        fill_with_pattern(features_plane, sizeof features_plane, SITES_PATTERN_SALT + 3);
        fill_with_pattern(continents_plane, sizeof continents_plane, SITES_PATTERN_SALT + 1);
        fill_with_pattern(region_counts, sizeof region_counts, SITES_PATTERN_SALT + 2);
        memory_by_handle[REGION_COUNTS_HANDLE] = region_counts;
        memory_by_handle[TERRAIN_HANDLE] = terrain_plane;
        memory_by_handle[FEATURES_HANDLE] = features_plane;
        memory_by_handle[CONTINENTS_HANDLE] = continents_plane;
        g_plane0_handle = TERRAIN_HANDLE;
        g_plane1_handle = FEATURES_HANDLE;
        g_plane2_handle = CONTINENTS_HANDLE;
        g_plane0 = terrain_plane;
        g_plane1 = features_plane;
        g_plane2 = continents_plane;
        g_plane3 = sites_plane;
        bytes_the_system_reports = SITES_BYTES;
        g_map_bytes = map_given.map_bytes;
        __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
        __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
        __builtin_memcpy(g_ortho_dx, side_columns, SIDE_STEPS);
        __builtin_memcpy(g_ortho_dy, side_rows, SIDE_STEPS);
        __builtin_memcpy(g_ring_dx, ring_columns, RING_STEPS);
        __builtin_memcpy(g_ring_dy, ring_rows, RING_STEPS);
        for (option = 0; option < 4; option++)
            g_world_opt[option] = map_given.world_options[option];
        for (option = 0; option < BUILD_MAP_TERRAIN_KINDS; option++)
            g_terrain_bonus[option] = map_given.terrain_resources[option];
        g_game.player_nation = map_given.player_nation;
        g_land_count = 0;
        g_x_lo = g_x_hi = g_y_lo = g_y_hi = 0;
        g_scenery_seed = 0;
        for (nation = 0; nation < 4; nation++)
            g_nations[nation].start_x = g_nations[nation].start_y = 0;
        generator_state = map_given.seed;
        clear_the_stack_below();
        build_map(map_given.loaded);
        write_exactly(terrain_plane, sizeof terrain_plane);
        write_exactly(features_plane, sizeof features_plane);
        write_exactly(continents_plane, sizeof continents_plane);
        write_exactly(&g_land_count, 2);
        write_exactly(&g_scenery_seed, 2);
        write_exactly(g_region_size, sizeof g_region_size);
        bounds[0] = g_x_lo;
        bounds[1] = g_x_hi;
        bounds[2] = g_y_lo;
        bounds[3] = g_y_hi;
        write_exactly(bounds, sizeof bounds);
        for (nation = 0; nation < 4; nation++) {
            write_exactly(&g_nations[nation].start_x, 1);
            write_exactly(&g_nations[nation].start_y, 1);
        }
        write_the_sites_plane_and_the_calls();
        write_generator_state();
    }
}

/* build_check
 * As for show_ship, build_check called a number of times in a row, the clock moved on by a
 * step between them, the system answering with the clock; the player has sent the opening
 * away, or not, before the first.
 * case:   the flag, whether the opening was sent away, whether its pages are over, the
 *         next page (16-bit each), when the last was shown, the clock at the first call
 *         (32-bit each), the clock's step, how many calls (16-bit each), then the opening as
 *         for show_ship
 * answer: the answers of the calls, one bit each from the lowest; whether the pages are
 *         over, the next page (16-bit each), when the last was shown (32-bit), then as for
 *         show_ship */
extern int build_check(int flag);

static void run_build_check_cases(void)
{
    struct {
        i16 flag;
        i16 sent_away;
        i16 over;
        i16 next_page;
        i32 last_shown;
        i32 first_ticks;
        i16 step;
        i16 checks;
        struct opening_given opening;
    } __attribute__((packed)) check_given;

    start_the_opening_runner();
    while (read_exactly(&check_given, sizeof check_given)) {
        u16 answers = 0;
        i16 check;

        set_up_the_opening(&check_given.opening);
        g_opening_dismissed = check_given.sent_away;
        g_tick_done = check_given.over;
        g_tick_index = check_given.next_page;
        g_tick_last = check_given.last_shown;
        for (check = 0; check < check_given.checks; check++) {
            ticks_to_report = check_given.first_ticks + (long)check * check_given.step;
            given.system_answer = (u32)ticks_to_report;
            answers |= (u16)(build_check(check_given.flag) << check);
        }
        write_exactly(&answers, 2);
        write_i16((i16)g_tick_done);
        write_i16((i16)g_tick_index);
        write_exactly(&g_tick_last, 4);
        write_the_opening_answer();
    }
    finish_the_opening_runner();
}

/* declaration_of_independence
 * As for woodcut_show, the window being adopted and the modal wait ending after as many tasks
 * as the system answers. Capitals and small letters are classed as the 1995 runtime classes
 * them. A letter's picture is as wide as signing_picture_width gives and 12 high. The calls
 * are noted from the case's first noted call on.
 * case:   the player's nation (16-bit), the leader names' table (four records), what the
 *         system answers (32-bit) and the first call noted (16-bit)
 * answer: how many calls were noted (one byte) and the calls */
#define CLASS_CAPITAL 4
#define CLASS_SMALL_LETTER 8

extern void declaration_of_independence(void);
extern unsigned char _ctype[257];

static int signing_picture_width(int resource) { return 4 + resource * 7 % 29; }
static int signing_picture_height(int resource)
{
    (void)resource;
    return 12;
}

/* The runtime's failed assertion ends the program; no case reaches one. */
__attribute__((weak)) void assert_fail(char *format, char *condition, char *file, int line)
{
    (void)format;
    (void)condition;
    (void)file;
    (void)line;
    __builtin_trap();
}

static void class_the_letters(void)
{
    int letter;

    for (letter = 0; letter < 26; letter++) {
        _ctype['A' + letter + 1] |= CLASS_CAPITAL;
        _ctype['a' + letter + 1] |= CLASS_SMALL_LETTER;
    }
}

static void run_declaration_of_independence_cases(void)
{
    struct {
        i16 player;
        unsigned char names[4 * sizeof(NationText)];
        u32 answer;
        i16 first_call;
    } __attribute__((packed)) signing_given;

    class_the_letters();
    adopting_a_stack_super_window = 1;
    do_task_listener = end_the_super_window_after_the_tasks_asked;
    picture_width_of = signing_picture_width;
    picture_height_of = signing_picture_height;
    noting_a_stretch = 1;
    while (read_exactly(&signing_given, sizeof signing_given)) {
        adopted_super_window = 0;
        tasks_handled = 0;
        g_modal_win = 0;
        g_modal_done = 0;
        __builtin_memset(&given, 0, sizeof given);
        given.system_answer = signing_given.answer;
        given.desktop[2] = 640;
        given.desktop[3] = 480;
        picture_given.width = 640;
        picture_given.height = 480;
        g_game.player_nation = signing_given.player;
        __builtin_memcpy(g_nation_text, signing_given.names, sizeof signing_given.names);
        first_call_noted = signing_given.first_call;
        calls_passed_over = 0;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        declaration_of_independence();
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    noting_a_stretch = 0;
    picture_height_of = 0;
    picture_width_of = 0;
    do_task_listener = 0;
    adopting_a_stack_super_window = 0;
    adopted_super_window = 0;
}

/* ReportWin_ReportsContinental: on a report window whose dialog part has no controls yet,
 * drawn once or twice, so that the second drawing deletes the button the first made. Misc
 * words are numbered as number_the_misc_words does, father f is named by text
 * f % STORED_TEXTS, unit kind k is drawn with row picture 0x40 + k and row picture p is
 * 8 and p's remainder by 5 high.
 * numbers: the power, the game's flags, the power's bells, the father they go toward, the
 *          rebels' share in hundredths, the power's population.
 * more after the case: the power's bits of founding fathers (four bytes), how many it has,
 *          the intervening power, the Crown's forces and the intervening power's (four
 *          each), how many times the report is drawn (16-bit each).
 * answer before the drawn answer: as for ReportWin_TradeRoute2, of the button made last,
 *          whether it calls ShowFloor.
 * answer's numbers: the power whose floor the button shows, whether counts are drawn over
 *          rows afterwards. */
#define CONGRESS_UNIT_PICTURES 0x40

__attribute__((weak)) unsigned char g_nation_population[4];

extern void ReportWin_ReportsContinental(ReportWin *report, int nation);

static void draw_ReportWin_ReportsContinental(void)
{
    struct {
        unsigned char father_bits[FATHER_NOTE_BYTES];
        i16 father_count;
        i16 intervention_nation;
        i16 royal_forces[4];
        i16 intervention_forces[4];
        i16 drawings;
    } __attribute__((packed)) congress_given;
    ReportWin *report = (ReportWin *)drawn_window;
    DialogWin *dialog = (DialogWin *)(drawn_window + PORT_DIALOG_BASE);
    i16 nation = drawn.numbers[0];
    Nation *record = &g_nations[nation];
    int entry;

    read_exactly(&congress_given, sizeof congress_given);
    for (entry = 0; entry < FATHER_SEATS; entry++)
        g_fathers[entry].name = (i16)(entry % STORED_TEXTS);
    for (entry = 0; entry < UNIT_KINDS; entry++)
        g_unit_types[entry].icon = (unsigned char)(CONGRESS_UNIT_PICTURES + entry);
    for (entry = 0; entry < ROW_PICTURES; entry++)
        g_icon_sprites[entry].area.bottom = 8 + entry % 5;
    number_the_misc_words();
    g_game.game_flags = drawn.numbers[1];
    record->bells = drawn.numbers[2];
    record->next_father = drawn.numbers[3];
    g_game.rebel_sentiment = drawn.numbers[4];
    g_nation_population[nation] = (unsigned char)drawn.numbers[5];
    __builtin_memcpy(record->father_bits, congress_given.father_bits, FATHER_NOTE_BYTES);
    record->fathers = (unsigned char)congress_given.father_count;
    g_game.intervention_nation = congress_given.intervention_nation;
    __builtin_memcpy(g_game.royal_forces, congress_given.royal_forces, sizeof g_game.royal_forces);
    __builtin_memcpy(g_game.force, congress_given.intervention_forces, sizeof g_game.force);
    dialog->first_ctl = 0;
    report->extra_btn = 0;
    init_button_listener = note_button_made;
    for (entry = 0; entry < congress_given.drawings; entry++)
        ReportWin_ReportsContinental(report, nation);
    init_button_listener = 0;
    write_made_report_button(report->extra_btn, dialog, (long)ShowFloor);
    drawn_result = g_congress_nation;
    second_drawn_result = g_draw_labels;
}
static void run_ReportWin_ReportsContinental_cases(void)
{
    run_drawn_cases(draw_ReportWin_ReportsContinental);
}

/* ReportWin_Score: on a report window, with SCORE_COLONIES colonies of SCORE_PEOPLE people
 * and SCORE_UNITS units given. Misc words are numbered as number_the_misc_words does,
 * father f is named by text f % STORED_TEXTS, difficulty level d by text
 * SCORE_DIFFICULTY_WORDS + d, the two seasons by SCORE_SEASON_WORDS and the one after, the
 * bells by SCORE_BELLS_WORD, power n's adjective by SCORE_ADJECTIVES + n and its leader by
 * "Leader" and the digit n. Unit kind k is drawn with row picture SCORE_UNIT_PICTURES + k
 * and does job score_unit_jobs[k].
 * numbers: the player's power; the game's flags; its level (low byte) and season (high
 *          byte); its year; the rebels' share; the mother country.
 * more after the case: the year independence was declared, hundreds and rest (one signed
 *          byte each); whether the page is drawn (16-bit); each European power's flags (a
 *          byte each); the player's founding fathers (four bytes); its gold (32-bit); the
 *          villages it burned (a byte); its bells (16-bit); how many colonies there are
 *          (16-bit), and each colony's power and population (a byte each) and its people's
 *          specialities (SCORE_PEOPLE bytes); how many units there are (16-bit), and each
 *          unit's owner and flags, kind and speciality (a byte each).
 * answer's numbers: the score; how far down the grid of people has reached. */
#define SCORE_COLONIES 3
#define SCORE_PEOPLE 4
#define SCORE_UNITS 6
#define SCORE_DIFFICULTY_WORDS 40
#define SCORE_SEASON_WORDS 46
#define SCORE_BELLS_WORD 48
#define SCORE_ADJECTIVES 50
#define SCORE_UNIT_PICTURES 0x40
#define SCORE_DIFFICULTY_LEVELS 5
#define SCORE_COLOUR 7
#define SCORE_BELLS_GOODS 18

static const signed char score_unit_jobs[UNIT_KINDS] = {
    0, 1, 2, 3, 4, 5, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
};


static void draw_ReportWin_Score(void)
{
    struct {
        signed char declaration[2];
        i16 draw;
        unsigned char power_flags[4];
        unsigned char father_bits[FATHER_NOTE_BYTES];
        int32_t gold;
        unsigned char villages_burned;
        i16 bells;
        i16 colony_count;
        struct {
            unsigned char nation;
            signed char pop;
            unsigned char spec[SCORE_PEOPLE];
        } colonies[SCORE_COLONIES];
        i16 unit_count;
        struct {
            unsigned char flags;
            unsigned char type;
            signed char spec;
        } units[SCORE_UNITS];
    } __attribute__((packed)) score_given;
    i16 nation = drawn.numbers[0];
    Nation *record = &g_nations[nation];
    int entry;

    read_exactly(&score_given, sizeof score_given);
    for (entry = 0; entry < FATHER_SEATS; entry++)
        g_fathers[entry].name = (i16)(entry % STORED_TEXTS);
    number_the_misc_words();
    for (entry = 0; entry < SCORE_DIFFICULTY_LEVELS; entry++)
        g_difficulty_words[entry] = (i16)(SCORE_DIFFICULTY_WORDS + entry);
    g_season_word[0] = SCORE_SEASON_WORDS;
    g_season_word[1] = SCORE_SEASON_WORDS + 1;
    g_goods_name_word[SCORE_BELLS_GOODS] = SCORE_BELLS_WORD;
    g_colour_table[0] = SCORE_COLOUR;
    __builtin_memset(g_nations, 0, 4 * sizeof g_nations[0]);
    __builtin_memset(g_nation_text, 0, 4 * sizeof g_nation_text[0]);
    for (entry = 0; entry < 4; entry++) {
        g_nation_adjective[entry] = (i16)(SCORE_ADJECTIVES + entry);
        __builtin_memcpy(g_nation_text[entry].leader, "Leader", 6);
        g_nation_text[entry].leader[6] = (char)('0' + entry);
        g_nations[entry].flags = score_given.power_flags[entry];
    }
    for (entry = 0; entry < UNIT_KINDS; entry++) {
        g_unit_types[entry].icon = (unsigned char)(SCORE_UNIT_PICTURES + entry);
        g_unit_type_class[entry] = score_unit_jobs[entry];
    }
    g_game.player_nation = nation;
    g_game.game_flags = drawn.numbers[1];
    g_game.difficulty = (unsigned char)low_byte(drawn.numbers[2]);
    g_game.season = high_byte(drawn.numbers[2]);
    g_game.year = drawn.numbers[3];
    g_game.rebel_sentiment = drawn.numbers[4];
    g_game.mother_country_idx = drawn.numbers[5];
    g_game.year_hi = score_given.declaration[0];
    g_game.year_lo = score_given.declaration[1];
    __builtin_memcpy(record->father_bits, score_given.father_bits, FATHER_NOTE_BYTES);
    record->gold = score_given.gold;
    record->villages_burned = score_given.villages_burned;
    record->bells = score_given.bells;
    g_game.colony_count = score_given.colony_count;
    for (entry = 0; entry < SCORE_COLONIES; entry++) {
        __builtin_memset(&g_colonies[entry], 0, sizeof g_colonies[entry]);
        g_colonies[entry].nation = score_given.colonies[entry].nation;
        g_colonies[entry].pop = score_given.colonies[entry].pop;
        __builtin_memcpy(g_colonies[entry].spec, score_given.colonies[entry].spec, SCORE_PEOPLE);
    }
    g_game.unit_count = score_given.unit_count;
    for (entry = 0; entry < SCORE_UNITS; entry++) {
        __builtin_memset(&g_units[entry], 0, sizeof g_units[entry]);
        g_units[entry].flags = score_given.units[entry].flags;
        g_units[entry].type = score_given.units[entry].type;
        g_units[entry].spec = score_given.units[entry].spec;
    }
    g_report_rect = &((ColChild *)drawn_window)->rect;
    g_layout_x = 0;
    g_layout_y = 0;
    drawn_result = (i16)ReportWin_Score((ReportWin *)drawn_window, score_given.draw);
    second_drawn_result = (i16)g_layout_y;
}
static void run_ReportWin_Score_cases(void) { run_drawn_cases(draw_ReportWin_Score); }

/* ColonyWin_LoadColony, given a window object of nought bytes as large as the screens'.
 * The trade routes' panel is told from the popups' tile by its left edge, ROUTE_PANEL_LEFT
 * against BACKGROUND_TILE_LEFT.
 * case:   the width and height of the picture loaded, and the first call noted (16-bit
 *         each; see note_call)
 * answer: how many calls were noted (one byte) and the calls */
#define ROUTE_PANEL_LEFT 0x180
#define BACKGROUND_TILE_LEFT 0x17f

__attribute__((weak)) Sprite g_route_panel_sprite;
extern void ColonyWin_LoadColony(void *window);

static void run_ColonyWin_LoadColony_cases(void)
{
    static char colony[SCREEN_OBJECT_BYTES];
    i16 colony_given[3];

    copy_to_port_listener = note_copy_to_port;
    noting_a_stretch = 1;
    while (read_exactly(colony_given, sizeof colony_given)) {
        __builtin_memset(colony, 0, sizeof colony);
        __builtin_memset(&g_route_panel_sprite, 0, sizeof g_route_panel_sprite);
        g_route_panel_sprite.bounds.left = ROUTE_PANEL_LEFT;
        __builtin_memset(&g_background_tile, 0, sizeof g_background_tile);
        g_background_tile.bounds.left = BACKGROUND_TILE_LEFT;
        picture_given.width = colony_given[0];
        picture_given.height = colony_given[1];
        first_call_noted = colony_given[2];
        calls_passed_over = 0;
        __builtin_memset(&given, 0, sizeof given);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        ColonyWin_LoadColony(colony);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    noting_a_stretch = 0;
    copy_to_port_listener = 0;
}

/* EuropeWin_LoadEurope, given a window object of pattern bytes as large as the screens'.
 * case:   one byte, not read
 * answer: how many calls were made on the system (one byte) and the calls */
extern void EuropeWin_LoadEurope(void *window);

static void run_EuropeWin_LoadEurope_cases(void)
{
    static char europe[SCREEN_OBJECT_BYTES];
    char unread;

    while (read_exactly(&unread, 1)) {
        fill_with_pattern(europe, sizeof europe, 49);
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        EuropeWin_LoadEurope(europe);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* KingRoom
 * The texts served are those of woodcut_show, then KING_TEXTS. The window object the routine
 * keeps on its stack is adopted. Each task handled is noted with which of the window's
 * handlers of a left click, a right click and a key after it send the window away, a bit
 * each, as the first number, and the same of the backdrop's, where one is open, as the
 * second; the window is sent away after as many tasks as the system answers. The nations'
 * names are the texts from KING_NATION_NAMES on, and pictures are as large as the screen.
 * case:   the scene, the mode and the player's nation (16-bit each); whether a backdrop is
 *         open, whether the music of events is switched on and whether the game's disc is
 *         in the drive (one byte each); the main window's and the backdrop's windows
 *         (32-bit each); the colour drawn with (one byte); what the system answers (32-bit)
 * answer: whether the window was sent away, whether the game's disc is in the drive and
 *         how many calls were made on the disc player (16-bit each); how many calls were
 *         made on the system (one byte) and the calls */
#define KING_TEXTS                                                                           \
    WOODCUT_TEXTS "VICEROY\0His Majesty\ngreets you\nunread\nViceroy\nThe Regent\nunread\n"  \
                  "for the\nunread\nshall_rule\n  long  \nand wisely\n\0"                    \
                  "VICEROY2\0Their Highnesses\ngreet you\nunread\nViceroy\nThe Stadtholder\n"  \
                  "unread\nfor the\nunread\nshall\n\nnever read\n\0"                          \
                  "KINGLOSE\0Traitors\n  all  \nfall\n\0"                                     \
                  "KINGWIN\0Very well\nThen\nunread\nGo\nfree\n\nnever read\n\0"
#define KING_NATION_NAMES 20

extern void KingRoom(int scene, int mode, void *unused);
extern void KingHowdy(void);

typedef void (*king_speaker)(int scene, int mode);

static void speak_in_the_kings_room(int scene, int mode) { KingRoom(scene, mode, 0); }

static void greet_the_viceroy(int scene, int mode)
{
    (void)scene;
    (void)mode;
    KingHowdy();
}

static i16 sends_away_on_click_or_key(void *window)
{
    EventTable *table = (EventTable *)((char *)window + PORT_SCREEN_DSIZE);

    return (i16)((table->on_lclick == (void *)set_done_flag_1008_b362)
                 | (table->on_rclick == (void *)set_done_flag_1008_b362) << 1
                 | (table->on_keydown_after == (void *)set_done_flag_1008_b37c) << 2);
}

static void send_the_king_away_after_the_tasks_asked(struct noted_call *note)
{
    note->numbers[0] = sends_away_on_click_or_key(adopted_dialog_part);
    if (g_backdrop_win != 0)
        note->numbers[1] = sends_away_on_click_or_key(g_backdrop_win);
    if (++tasks_handled == (int)given.system_answer)
        g_done_flag = 1;
}

static void run_king_cases(king_speaker speak)
{
    static EventWin backdrop;
    struct {
        i16 scene;
        i16 mode;
        i16 nation;
        signed char has_backdrop;
        signed char event_music;
        signed char game_disc;
        far_ref main_window;
        far_ref backdrop_window;
        unsigned char draw_color;
        u32 answer;
    } __attribute__((packed)) king_given;
    int nation;

    store_two_letter_texts();
    for (nation = 0; nation < 4; nation++)
        g_nation_name[nation] = (i16)(KING_NATION_NAMES + nation);
    serve_named_texts(KING_TEXTS);
    do_task_listener = send_the_king_away_after_the_tasks_asked;
    adopting_a_stack_window = 1;
    while (read_exactly(&king_given, sizeof king_given)) {
        adopted_dialog_part = 0;
        tasks_handled = 0;
        fill_with_pattern(&g_main_win, sizeof g_main_win, 47);
        ((Screen *)&g_main_win)->win = (void *)king_given.main_window;
        fill_with_pattern(&backdrop, sizeof backdrop, 48);
        ((Screen *)&backdrop)->win = (void *)king_given.backdrop_window;
        g_backdrop_win = king_given.has_backdrop ? &backdrop : 0;
        g_game.player_nation = king_given.nation;
        g_draw_color = king_given.draw_color;
        g_done_flag = 7;
        g_sound_music = 0;
        g_sound_event_music = king_given.event_music;
        g_sound_effects = 0;
        g_cd_is_game_disc = king_given.game_disc;
        player_calls_made = 0;
        __builtin_memset(&given, 0, sizeof given);
        given.system_answer = king_given.answer;
        picture_given.width = 640;
        picture_given.height = 480;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        speak(king_given.scene, king_given.mode);
        write_i16((i16)g_done_flag);
        write_i16((i16)g_cd_is_game_disc);
        write_i16(player_calls_made);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    adopting_a_stack_window = 0;
    adopted_dialog_part = 0;
    do_task_listener = 0;
    serve_named_texts(0);
    g_backdrop_win = 0;
}
static void run_KingRoom_cases(void) { run_king_cases(speak_in_the_kings_room); }
/* KingHowdy, given the cases of KingRoom, whose scene and mode it does not read. */
static void run_KingHowdy_cases(void) { run_king_cases(greet_the_viceroy); }

/* show_work_buffer_dialog
 * The window object the routine keeps on its stack is adopted. Each task handled is noted as
 * for KingRoom, with whether the window's handler of its closing is
 * work_buffer_dismiss_handler as the third number; the window is closed, through that
 * handler, after as many tasks as the system answers. No backdrop is open.
 * case:   the map port's width and height (16-bit each), its window and the main window's
 *         (32-bit each), and what the system answers (32-bit)
 * answer: whether the work buffer is sent away afterwards (16-bit); how many calls were
 *         made on the system (one byte) and the calls */
extern void show_work_buffer_dialog(void);
extern int work_buffer_dismiss_handler(void);
extern int g_work_buffer_dismissed;

static void close_the_work_buffer_after_the_tasks_asked(struct noted_call *note)
{
    EventTable *table = (EventTable *)((char *)adopted_dialog_part + PORT_SCREEN_DSIZE);

    note->numbers[0] = sends_away_on_click_or_key(adopted_dialog_part);
    note->numbers[2] = table->on_close == (void *)work_buffer_dismiss_handler;
    if (++tasks_handled == (int)given.system_answer)
        work_buffer_dismiss_handler();
}

static void run_show_work_buffer_dialog_cases(void)
{
    struct {
        i16 width;
        i16 height;
        far_ref map_window;
        far_ref main_window;
        u32 answer;
    } __attribute__((packed)) buffer_given;

    do_task_listener = close_the_work_buffer_after_the_tasks_asked;
    copy_to_port_listener = note_copy_to_port;
    adopting_a_stack_window = 1;
    g_backdrop_win = 0;
    while (read_exactly(&buffer_given, sizeof buffer_given)) {
        adopted_dialog_part = 0;
        tasks_handled = 0;
        fill_with_pattern(&g_main_win, sizeof g_main_win, 51);
        ((Screen *)&g_main_win)->win = (void *)buffer_given.main_window;
        __builtin_memset(&g_map_port, 0, sizeof g_map_port);
        g_map_port.w = buffer_given.width;
        g_map_port.h = buffer_given.height;
        g_map_port.win = (void *)buffer_given.map_window;
        g_work_buffer_dismissed = 0;
        __builtin_memset(&given, 0, sizeof given);
        given.system_answer = buffer_given.answer;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        show_work_buffer_dialog();
        write_i16((i16)g_work_buffer_dismissed);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
    adopting_a_stack_window = 0;
    adopted_dialog_part = 0;
    do_task_listener = 0;
    copy_to_port_listener = 0;
}

/* PediaWin_DoJobArticle
 * Job j is named by stored text j and its expert by stored text j + SPECIALTIES; building b by
 * stored text (40 + b) % STORED_TEXTS. Goods and the line about fish are named as for
 * PediaWin_DoCargoArticle. Every job worked in a building is worked first in building
 * numbers[3], and building b is built up into b + 1, or into numbers[4] where b % 3 is 2.
 * Row picture p is 8 + p % 5 high; a building's picture is as wide and as high as
 * job_building_width and job_building_height give. The encyclopedia's words and the jobs'
 * articles of JOB_TEXTS are served by name.
 * numbers: how many entries are listed, the place of the one chosen (-1 for none), the first
 *          entry's job, the job's first building, the building the last of a line is built
 *          up into. */
#define JOB_TEXTS                                                                              \
    "PEDIA\0Cargo\nUnits\nTerrain\nJobs\nBuildings\nFounding Father\nConcepts\n\0"             \
    "JOB0\0Farmers farm\0"                                                                     \
    "JOB3\0{Cotton} planter\0"                                                                 \
    "JOB8\0Fish^and more fish\0"                                                               \
    "JOB10\0Tobacco\0"                                                                         \
    "JOB13\0Hammers\0"                                                                         \
    "JOB16\0\0"                                                                                \
    "JOB17\0Bells ring\0"                                                                      \
    "JOB18\0The last that makes\0"                                                             \
    "JOB19\0Makes nothing\0"                                                                   \
    "JOB26\0Twenty six\0"                                                                      \
    "JOB27\0Converts\0"                                                                        \
    "\0"
#define JOB_GROUP 3
#define JOB_BUILDINGS 42
#define JOBS_IN_BUILDINGS 19
extern void PediaWin_DoJobArticle(PediaWin *o);

static int job_building_width(int resource) { return 12 + resource % 5; }
static int job_building_height(int resource) { return resource % 6 * 5 - 3; }

static void draw_PediaWin_DoJobArticle(void)
{
    PediaWin *window = (PediaWin *)drawn_window;
    VList *list = (VList *)window->list;
    int number;

    for (number = 0; number < GOODS_NAMES; number++)
        g_goods_name_word[number] = (i16)number;
    for (number = 0; number < SPECIALTIES; number++) {
        g_spec_recs[number].name = (i16)number;
        g_spec_recs[number].expert = (i16)(SPECIALTIES + number);
    }
    for (number = 0; number < JOB_BUILDINGS; number++) {
        g_buildings[number].name = (i16)((40 + number) % STORED_TEXTS);
        g_buildings[number].next_level =
            (signed char)(number % 3 == 2 ? drawn.numbers[4] : number + 1);
    }
    for (number = 0; number < JOBS_IN_BUILDINGS; number++)
        g_building_of_job[number] = (signed char)drawn.numbers[3];
    for (number = 0; number < ROW_PICTURES; number++)
        g_icon_sprites[number].area.bottom = 8 + number % 5;
    g_misc_words[MISC_FISH] = 60;
    picture_width_of = job_building_width;
    picture_height_of = job_building_height;
    construct_index_list(list);
    for (number = 0; number < drawn.numbers[0]; number++)
        PediaWin_AddString(window, 0, JOB_GROUP, drawn.numbers[2] + number);
    window->sel = drawn.numbers[1];
    serve_named_texts(JOB_TEXTS);
    PediaWin_DoJobArticle(window);
    serve_named_texts(0);
    picture_height_of = 0;
    picture_width_of = 0;
    g_wrap_font = 0;
    PediaWin_EmptyStringList(window);
    destroy_index_list(list);
}
static void run_PediaWin_DoJobArticle_cases(void) { run_drawn_cases(draw_PediaWin_DoJobArticle); }

/* PediaWin_DoBuildingsArticle
 * Jobs, experts, goods and buildings are named, and buildings' pictures sized, as for
 * PediaWin_DoJobArticle. Every building is worked by job numbers[3] and built up from building
 * numbers[4]. The encyclopedia's words and the buildings' articles of BUILDING_TEXTS are served
 * by name.
 * The stored text that says "prerequisite" is MISC_PREREQUISITE_WORD. The font to wrap
 * texts in is the title font before.
 * numbers: how many entries are listed, the place of the one chosen (-1 for none), the first
 *          entry's building, the job worked in every building, the building every building is
 *          built up from
 * answer:  the place among wrap_fonts of the font to wrap texts in, after. */
#define BUILDING_TEXTS                                                                         \
    "PEDIA\0Cargo\nUnits\nTerrain\nJobs\nBuildings\nFounding Father\nConcepts\n\0"             \
    "BUILDING0\0A stockade\0"                                                                  \
    "BUILDING3\0{Armory} works\0"                                                              \
    "BUILDING5\0Five^lines\0"                                                                  \
    "BUILDING12\0Large text\0"                                                                 \
    "BUILDING13\0\0"                                                                           \
    "BUILDING14\0Large too\0"                                                                  \
    "BUILDING15\0Docks\0"                                                                      \
    "BUILDING16\0No picture\0"                                                                 \
    "BUILDING31\0No picture either\0"                                                          \
    "BUILDING41\0The last\0"                                                                   \
    "\0"
#define BUILDING_GROUP 4
#define MISC_PREREQUISITE 188
#define MISC_PREREQUISITE_WORD 55
#define WRAP_FONTS ((int)(sizeof wrap_fonts / sizeof wrap_fonts[0]))
extern void PediaWin_DoBuildingsArticle(PediaWin *o);

static void draw_PediaWin_DoBuildingsArticle(void)
{
    PediaWin *window = (PediaWin *)drawn_window;
    VList *list = (VList *)window->list;
    int number;

    for (number = 0; number < GOODS_NAMES; number++)
        g_goods_name_word[number] = (i16)number;
    for (number = 0; number < SPECIALTIES; number++)
        g_spec_recs[number].expert = (i16)(SPECIALTIES + number);
    for (number = 0; number < JOB_BUILDINGS; number++) {
        g_buildings[number].name = (i16)((40 + number) % STORED_TEXTS);
        g_buildings[number].prev_level = (signed char)drawn.numbers[4];
        g_job_of_building[number] = (signed char)drawn.numbers[3];
    }
    g_misc_words[MISC_PREREQUISITE] = MISC_PREREQUISITE_WORD;
    g_wrap_font = wrap_fonts[0];
    picture_width_of = job_building_width;
    picture_height_of = job_building_height;
    construct_index_list(list);
    for (number = 0; number < drawn.numbers[0]; number++)
        PediaWin_AddString(window, 0, BUILDING_GROUP, drawn.numbers[2] + number);
    window->sel = drawn.numbers[1];
    serve_named_texts(BUILDING_TEXTS);
    PediaWin_DoBuildingsArticle(window);
    serve_named_texts(0);
    drawn_result = -1;
    for (number = 0; number < WRAP_FONTS; number++)
        if (g_wrap_font == wrap_fonts[number])
            drawn_result = (i16)number;
    picture_height_of = 0;
    picture_width_of = 0;
    g_wrap_font = 0;
    PediaWin_EmptyStringList(window);
    destroy_index_list(list);
}
static void run_PediaWin_DoBuildingsArticle_cases(void)
{
    run_drawn_cases(draw_PediaWin_DoBuildingsArticle);
}

/* PediaWin_DoTerrainArticle
 * Terrain t is named by stored text t and moves at a cost of t + 1, and defends by t % 4;
 * each job of numbers[3]'s bits yields the job's number and two more on every terrain, and
 * every terrain has the bonus resource numbers[4]. Jobs and misc words are named as for
 * PediaWin_DoJobArticle and number_the_misc_words, resource r by stored text 30 + r and the
 * forest by stored text 50. Ground g is the picture 0x300 + g, the other terrain pictures
 * 0x400 and up, and the forest pattern's square i takes picture i * 5 % 16 of its kind. The
 * window's port is numbers[5] high. The encyclopedia's words and the terrains' articles of
 * TERRAIN_TEXTS are served by name.
 * numbers: how many entries are listed, the place of the one chosen (-1 for none), the first
 *          entry's terrain, the jobs the terrains yield to, the terrains' bonus resource, the
 *          port's height. */
#define TERRAIN_TEXTS                                                                          \
    "PEDIA\0Cargo\nUnits\nTerrain\nJobs\nBuildings\nFounding Father\nConcepts\n\0"             \
    "TERRAIN0\0Tundra\0"                                                                       \
    "TERRAIN1\0{Desert} sands\0"                                                               \
    "TERRAIN3\0Three\0"                                                                        \
    "TERRAIN8\0Boreal^forest\0"                                                                \
    "TERRAIN9\0\0"                                                                             \
    "TERRAIN15\0Fifteen\0"                                                                     \
    "TERRAIN16\0Sixteen\0"                                                                     \
    "TERRAIN17\0Seventeen\0"                                                                   \
    "TERRAIN23\0Twenty three\0"                                                                \
    "TERRAIN24\0Arctic\0"                                                                      \
    "TERRAIN25\0Ocean\0"                                                                       \
    "TERRAIN26\0Sea lane\0"                                                                    \
    "TERRAIN27\0Mountains\0"                                                                   \
    "TERRAIN28\0Hills\0"                                                                       \
    "\0"
#define TERRAIN_GROUP 2
#define TERRAINS 29
#define TERRAIN_BASES 0x1b
#define TERRAIN_PICTURES 0xbe
#define TERRAIN_JOBS 9
#define RESOURCE_NAMES 14
#define FEATURE_FOREST 0
extern void PediaWin_DoTerrainArticle(PediaWin *o);
extern int g_terrain_bonus[];

static void draw_PediaWin_DoTerrainArticle(void)
{
    PediaWin *window = (PediaWin *)drawn_window;
    VList *list = (VList *)window->list;
    int number;
    int job;

    for (number = 0; number < SPECIALTIES; number++)
        g_spec_recs[number].name = (i16)number;
    number_the_misc_words();
    for (number = 0; number < TERRAINS; number++) {
        __builtin_memset(&g_terrain_rows[number], 0, sizeof g_terrain_rows[number]);
        g_terrain_rows[number].name = (unsigned short)number;
        g_terrain_rows[number].movement = (unsigned char)(number + 1);
        g_terrain_rows[number].defence = (unsigned char)(number % 4);
        for (job = 0; job < TERRAIN_JOBS; job++)
            if (drawn.numbers[3] >> job & 1)
                ((unsigned char *)g_terrain_rows[number].yield)[job] = (unsigned char)(job + 2);
        g_terrain_bonus[number] = drawn.numbers[4];
    }
    for (number = 0; number < RESOURCE_NAMES; number++)
        g_resource_name[number] = (i16)(30 + number);
    g_feature_words[FEATURE_FOREST] = 50;
    for (number = 0; number < TERRAIN_BASES; number++) {
        __builtin_memset(&g_art_base[number], 0, sizeof g_art_base[number]);
        g_art_base[number].bounds.left = 0x300 + number;
    }
    for (number = 0; number < TERRAIN_PICTURES; number++) {
        __builtin_memset(&g_terrain_sprites[number], 0, sizeof g_terrain_sprites[number]);
        g_terrain_sprites[number].bounds.left = 0x400 + number;
    }
    for (number = 0; number < 9; number++)
        g_forest_pattern.b[number] = (unsigned char)(number * 5 % 16);
    ((GRPort *)drawn_window)->h = drawn.numbers[5];
    construct_index_list(list);
    for (number = 0; number < drawn.numbers[0]; number++)
        PediaWin_AddString(window, 0, TERRAIN_GROUP, drawn.numbers[2] + number);
    window->sel = drawn.numbers[1];
    serve_named_texts(TERRAIN_TEXTS);
    PediaWin_DoTerrainArticle(window);
    serve_named_texts(0);
    g_wrap_font = 0;
    PediaWin_EmptyStringList(window);
    destroy_index_list(list);
}
static void run_PediaWin_DoTerrainArticle_cases(void)
{
    run_drawn_cases(draw_PediaWin_DoTerrainArticle);
}

/* ColonyWin_DoBuildingFizzle
 * The colony screen names its colony as for ColonyWin_DrawMarket. The window's port has the
 * pixels DRAWN_PIXELS and the rows DRAWN_ROWS. Place i of the colony screen holds the
 * building of the case's layout, and is at (8 * i, 3 * i + 1). A building's picture is as wide
 * and as high as building_picture_width and building_picture_height give, and the ports the
 * system makes are given rows.
 * numbers: the colony; the new building; which of the stockade (1), the warehouse (2) and the
 *          stables (4) the colony has; whether the icons' counts are shown; how many colonies
 *          there are; the layout: 0 for places holding the buildings from 0 on, 1 for from 14
 *          down, 2 for the warehouse and the stables at every other place
 * more:    the game's random numbers, low word first
 * answer:  the game's random numbers after (32-bit), before the drawn answer; the drawn
 *          answer's numbers are the new building and whether labels are drawn, after */
#define DRAWN_PIXELS ((void *)0x10603900)
#define DRAWN_ROWS ((void *)0x10603a00)
#define COLONY_PLACES 15

extern void ColonyWin_DoBuildingFizzle(void *window);

static int building_picture_width(int resource) { return 10 + resource % 9; }
static int building_picture_height(int resource) { return 6 + resource % 4; }

static signed char building_of_layout(int layout, int place)
{
    if (layout == 1)
        return COLONY_PLACES - 1 - place;
    if (layout == 2)
        return place % 2 ? 17 : 15;
    return place;
}

static void draw_ColonyWin_DoBuildingFizzle(void)
{
    int number_place = colony_number_place();
    int colony = drawn.numbers[0];
    int owned = drawn.numbers[2];
    int place;

    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    *(i16 *)(drawn_window + number_place) = colony;
    ((GRPort *)drawn_window)->bits = DRAWN_PIXELS;
    ((GRPort *)drawn_window)->rows = DRAWN_ROWS;
    g_game.colony_count = drawn.numbers[4];
    __builtin_memset(g_colonies[colony].flags, 0, sizeof g_colonies[colony].flags);
    if (owned & 1)
        g_colonies[colony].flags[0] |= 1;
    if (owned & 2)
        g_colonies[colony].flags[1] |= 0x80;
    if (owned & 4)
        g_colonies[colony].flags[2] |= 0x02;
    g_new_building = drawn.numbers[1];
    g_show_icon_counts = (unsigned char)drawn.numbers[3];
    g_draw_labels = 0x77;
    for (place = 0; place < COLONY_PLACES; place++) {
        g_site_building[place] = building_of_layout(drawn.numbers[5], place);
        g_site_pos[place].x = 8 * place;
        g_site_pos[place].y = 3 * place + 1;
    }
    generator_state = (u32)(u16)drawn.more[0] | (u32)(u16)drawn.more[1] << 16;
    picture_width_of = building_picture_width;
    picture_height_of = building_picture_height;
    made_ports_get_rows = 1;
    ColonyWin_DoBuildingFizzle((void *)drawn_window);
    made_ports_get_rows = 0;
    picture_height_of = 0;
    picture_width_of = 0;
    write_exactly(&generator_state, 4);
    drawn_result = (i16)g_new_building;
    second_drawn_result = (i16)g_draw_labels;
}
static void run_ColonyWin_DoBuildingFizzle_cases(void)
{
    run_drawn_cases(draw_ColonyWin_DoBuildingFizzle);
}

static void run_ShowHallOfFame_cases(void) { run_fame_cases(show_fame_with_no_entry); }
static void run_hall_of_fame_with_entry_cases(void) { run_fame_cases(show_fame_with_entry); }

static void run_ColChild_InitCWin_style_ncparent_cases(void)
{
    run_child_making_cases(make_with_style_and_parent);
}

static void run_ColChild_InitCWin_style_nc_cases(void) { run_child_making_cases(make_with_style); }

static void run_ColChild_InitCWin_nc_parent_cases(void)
{
    run_child_making_cases(make_with_parent);
}

static void run_ColChild_InitCWin_cases(void) { run_child_making_cases(make_plainly); }

static void run_ColChild_InitCWin_nc_cases(void) { run_child_making_cases(make_without_style); }

static void run_ColChild_InitCWin_style_cases(void) { run_child_making_cases(make_with_button); }

/* MainWin_DefaultDesktop: as a system case, on the main screen's windows, every byte of
 * which is nought but what follows. The main window's window is the window given. The
 * report shows a report, runs as a modal window when the long number given's low byte is
 * not nought, and its modal loop runs; the encyclopedia is modal when the window object's
 * byte for taking no input is not nought; the window whose modal loop runs is marked. The
 * panel's drawing port is the second number given wide and the third tall. Each window
 * object has a window of its own. The answer's number is the window whose modal loop runs
 * afterwards, and its pair the report and the group of entries shown afterwards. The map
 * window's dialog part and the map window object may be placed apart, so both hold the
 * map's window. */
#define MAIN_SCREEN_DIALOG_BASE 0x26
#define MAIN_REPORT_WINDOW 0x0b0c0001
#define MAIN_PEDIA_WINDOW 0x0b0c0002
#define MAIN_MAP_WINDOW 0x0b0c0003
#define MAIN_SMALL_MAP_WINDOW 0x0b0c0004
#define MAIN_PANEL_WINDOW 0x0b0c0005
_Static_assert(PORT_DIALOG_BASE == MAIN_SCREEN_DIALOG_BASE, "the dialog part's place");
extern void MainWin_DefaultDesktop(MainWin *unused);
__attribute__((weak)) ReportWin g_report_window;
__attribute__((weak)) PediaWin main_pedia_object __asm__("g_pedia_win");
__attribute__((weak)) MiniWin main_small_map_object __asm__("g_mini_win");
__attribute__((weak)) unsigned char main_panel_object[STAT_WINDOW_BYTES] __asm__("g_stat_win");
__asm__(".weak g_info_win_dlg\n.set g_info_win_dlg, g_stat_win + 0x26\n"
        ".weak g_mini_win_dlg\n.set g_mini_win_dlg, g_mini_win + 0x26\n"
        ".weak g_map_window_dlg\n.set g_map_window_dlg, g_map_window + 0x26\n");

static DialogWin *dialog_part_of(void *window)
{
    return (DialogWin *)((char *)window + MAIN_SCREEN_DIALOG_BASE);
}

static void set_main_screen_windows(void)
{
    GRPort *panel_port = (GRPort *)main_panel_object;

    __builtin_memset(&g_report_window, 0, sizeof g_report_window);
    __builtin_memset(&main_pedia_object, 0, sizeof main_pedia_object);
    __builtin_memset(&main_small_map_object, 0, sizeof main_small_map_object);
    __builtin_memset(main_panel_object, 0, sizeof main_panel_object);
    __builtin_memset(&g_map_window, 0, sizeof g_map_window);
    fill_with_pattern(&g_main_win, sizeof g_main_win, 47);
    ((Screen *)&g_main_win)->win = (void *)given.window;
    g_report_window.kind = REPORT_SHOWN;
    g_report_window.modal = (unsigned char)given.long_number;
    dialog_part_of(&g_report_window)->running = 1;
    dialog_part_of(&g_report_window)->win = (void *)MAIN_REPORT_WINDOW;
    main_pedia_object.modal = given.disabled;
    dialog_part_of(&main_pedia_object)->win = (void *)MAIN_PEDIA_WINDOW;
    dialog_part_of(&g_map_window)->win = (void *)MAIN_MAP_WINDOW;
    ((Screen *)&g_map_window_dlg)->win = (void *)MAIN_MAP_WINDOW;
    dialog_part_of(&main_small_map_object)->win = (void *)MAIN_SMALL_MAP_WINDOW;
    dialog_part_of(main_panel_object)->win = (void *)MAIN_PANEL_WINDOW;
    panel_port->w = given.numbers[1];
    panel_port->h = given.numbers[2];
    g_modal_win = (EventWin *)MODAL_WINDOW_MARK;
}

static void run_MainWin_DefaultDesktop_cases(void)
{
    while (read_system_case()) {
        set_main_screen_windows();
        MainWin_DefaultDesktop(&g_main_win);
        write_system_answer_with_pair((far_ref)g_modal_win, g_report_window.kind,
                                      main_pedia_object.category);
    }
}

/* Popup_exec
 * case:   as for Popup_draw, drawn once, then whether another popup is current, the report
 *         the report window shows, the popup's tribe (KEEP_THE_TRIBE for its layout's), flags added to the popup's, its answer
 *         before, how many tasks its modal loop handles, the task, counted over both of its
 *         loops, at which a handler answers it, the answer the handler gives, which of its
 *         check boxes the handler changes (a bit each from the lowest), whether a text is
 *         given to copy into, and how far the clock moves at each reading (16-bit each);
 *         then what the clock says first (32-bit). The report window's dialog part holds
 *         MAIN_REPORT_WINDOW, and every byte of the name slots and the text starts as EXEC_FILL.
 * answer: what the routine gives, the popup's flags and answer, whether it is the current
 *         popup, whether the main window takes no input, the popup's tribe, figure and
 *         nation (16-bit each); what the clock says next (32-bit); the flags of each of
 *         EXEC_ITEM_SLOTS items, nought past its last (16-bit); the text and the name
 *         slots; how many calls on the system were noted (one byte) and the calls, each
 *         task noted with the game's modal window.
 * The handler that answers the popup numbers its controls' windows, so that each has its own.
 * Colours are not set back over the trade routes report, where none were kept (B106): the
 * palette's stand-in notes no such setting. */
extern int Popup_exec(Popup *popup, char *text);
extern char g_name_slots[][80];
__asm__(".weak g_report_window_dlg\n.set g_report_window_dlg, g_report_window + 0x26\n");

#define EXEC_ITEM_SLOTS 24
#define EXEC_TEXT_BYTES 0x50
#define EXEC_NAME_SLOT_BYTES (7 * 80)
#define EXEC_FILL 0x5a
#define TRADE_ROUTES_REPORT 0x63
#define POPUP_ANSWERED 0x400
/* A tribe given that leaves the popup's tribe as its layout sets it, whose anger that sets. */
#define KEEP_THE_TRIBE 0x7fff

struct exec_case {
    i16 another_current;
    i16 report;
    i16 tribe;
    i16 added_flags;
    i16 answer_before;
    i16 modal_tasks;
    i16 answering_task;
    i16 answer;
    i16 flipped_checks;
    i16 has_text;
    i16 tick_step;
    i32 ticks;
} __attribute__((packed));

static struct exec_case exec_given;

static far_ref modal_window_mark(void)
{
    return g_modal_win == 0 ? 0 : where_object_is(g_modal_win);
}

static void answer_the_popup_at_the_tasks_asked(struct noted_call *note)
{
    int check;

    note->long_number = modal_window_mark();
    tasks_handled++;
    if (tasks_handled == exec_given.modal_tasks) {
        EventWin_EndModal((EventWin *)((char *)popup.win + PORT_DIALOG_BASE));
        g_modal_done = 1;
    }
    if (tasks_handled != exec_given.answering_task)
        return;
    popup.result = exec_given.answer;
    popup.flags |= POPUP_ANSWERED;
    number_control_windows();
    for (check = 0; check < popup.n_items; check++)
        if (exec_given.flipped_checks & (1 << check))
            popup.checks[check].checked = !popup.checks[check].checked;
}

static void write_exec_item_flags(void)
{
    const PopupItem *item = popup.items;
    int place;

    for (place = 0; place < EXEC_ITEM_SLOTS; place++) {
        write_i16(item != 0 ? item->flags : 0);
        if (item != 0)
            item = item->next;
    }
}

/* Runs a case's popup with `run`, which copies what was typed into its first box to `text`
 * where it can. */
static void run_exec_cases(int (*run)(Popup *popup, char *text))
{
    i16 drawings;
    i16 first_call;
    char text[EXEC_TEXT_BYTES];
    int answer;

    start_drawing_popups();
    do_task_listener = answer_the_popup_at_the_tasks_asked;
    while (read_drawn_popup(&drawings, &first_call)
           && read_exactly(&exec_given, sizeof exec_given)) {
        __builtin_memset(&g_report_window, 0, sizeof g_report_window);
        g_report_window.kind = exec_given.report;
        dialog_part_of(&g_report_window)->win = (void *)MAIN_REPORT_WINDOW;
        if (exec_given.tribe != KEEP_THE_TRIBE)
            g_popup_tribe = exec_given.tribe;
        popup.flags |= exec_given.added_flags;
        popup.result = exec_given.answer_before;
        if (exec_given.another_current)
            g_cur_dialog = &popup;
        __builtin_memset(text, EXEC_FILL, sizeof text);
        __builtin_memset(g_name_slots, EXEC_FILL, EXEC_NAME_SLOT_BYTES);
        ticks_to_report = exec_given.ticks;
        ticks_step = exec_given.tick_step;
        tasks_handled = 0;
        g_modal_done = 0;
        palette_fills_noted = exec_given.report != TRADE_ROUTES_REPORT;
        unlocks_asked = 0;
        heap_block_unlocks_asked = 0;
        note_from(first_call);
        answer = run(&popup, exec_given.has_text ? text : 0);
        noting_a_stretch = 0;
        palette_fills_noted = 1;
        ticks_step = 0;
        write_i16(answer);
        write_i16(popup.flags);
        write_i16(popup.result);
        write_i16(g_cur_dialog == &popup);
        write_i16(((Screen *)&g_main_win)->disabled);
        write_i16(g_popup_tribe);
        write_i16(g_popup_dude);
        write_i16(g_popup_nation);
        write_exactly(&ticks_to_report, sizeof ticks_to_report);
        write_exec_item_flags();
        write_exactly(text, sizeof text);
        write_exactly(g_name_slots, EXEC_NAME_SLOT_BYTES);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
        forget_drawn_popup();
    }
    do_task_listener = 0;
    stop_drawing_popups();
}

static void run_Popup_exec_cases(void) { run_exec_cases(Popup_exec); }

/* popup_run_thunk_*
 * case and answer: as for Popup_exec, with no text given. */
#define POPUP_RUN_THUNK_RUNNER(routine)                                                         \
    extern int routine(void *popup);                                                           \
    static int run_##routine(Popup *popup, char *unused_text)                                  \
    {                                                                                          \
        (void)unused_text;                                                                     \
        return routine(popup);                                                                 \
    }                                                                                          \
    static void run_##routine##_cases(void) { run_exec_cases(run_##routine); }
POPUP_RUN_THUNK_RUNNER(popup_run_thunk_1008_cd83)
POPUP_RUN_THUNK_RUNNER(popup_run_thunk_1010_e4b1)
POPUP_RUN_THUNK_RUNNER(popup_run_thunk_1018_b44f)
POPUP_RUN_THUNK_RUNNER(popup_run_thunk_1020_a903)
POPUP_RUN_THUNK_RUNNER(popup_run_thunk_1028_e46b)
POPUP_RUN_THUNK_RUNNER(popup_run_thunk_1030_ebe7)
POPUP_RUN_THUNK_RUNNER(popup_run_thunk_1048_de13)

/* popup_run_default, which the header declares with its popup's type
 * case and answer: as for Popup_exec, with no text given. */
static int run_popup_run_default(Popup *popup, char *unused_text)
{
    (void)unused_text;
    return popup_run_default(popup);
}
static void run_popup_run_default_cases(void) { run_exec_cases(run_popup_run_default); }

/* MainWin_ResetWindows
 * The main window object handed over is main_window_to_reset, its windows where the 1995
 * program's class places them, which the oracle's 32-bit build keeps. The map, the panel
 * and the small map are game windows of nought holding MAIN_MAP_WINDOW,
 * MAIN_PANEL_WINDOW and MAIN_SMALL_MAP_WINDOW, the map and the small map laid out again by
 * lay_out_again; the report and the encyclopedia are as set_main_screen_windows sets the
 * game's. The game's main window is the objects' window and has a menu.
 * case:   as for a system case: the cursor's column and row and the game's flags are the
 *         three numbers, the report's modal mark the 32-bit number and the encyclopedia's
 *         the byte
 * answer: as for a system case, the number being which window's event is handled (1 the
 *         map, 2 the panel, 3 the small map) above the game's flags, and the pair where
 *         the map is centred */
#define RESET_MAP_PLACE 0x8e
#define RESET_SMALL_MAP_PLACE 0x816
#define RESET_PANEL_PLACE 0xf9c
#define RESET_REPORT_PLACE 0x173c
#define RESET_PEDIA_PLACE 0x32b2
#define RESET_MAIN_WINDOW_BYTES (RESET_PEDIA_PLACE + sizeof(PediaWin))
_Static_assert(RESET_SMALL_MAP_PLACE - RESET_MAP_PLACE == sizeof(MapWin), "the map's size");
_Static_assert(RESET_PANEL_PLACE - RESET_SMALL_MAP_PLACE == sizeof(MiniWin),
               "the small map's size");
_Static_assert(RESET_REPORT_PLACE - RESET_PANEL_PLACE == STAT_WINDOW_BYTES, "the panel's size");
enum { RESET_MAP = 1, RESET_PANEL, RESET_SMALL_MAP };

extern void MainWin_ResetWindows(MainWin *window);

static unsigned char main_window_to_reset[RESET_MAIN_WINDOW_BYTES];

static GameWin *game_window_at(int place)
{
    return (GameWin *)(main_window_to_reset + place);
}

static void set_up_window_to_reset(int place, far_ref window, int has_relayout)
{
    dialog_part_of(game_window_at(place))->win = (void *)window;
    game_window_at(place)->relayout = has_relayout ? (void *)lay_out_again : 0;
}

static int window_reset_last(void)
{
    if (g_current_window == (void *)dialog_part_of(game_window_at(RESET_MAP_PLACE)))
        return RESET_MAP;
    if (g_current_window == (void *)dialog_part_of(game_window_at(RESET_PANEL_PLACE)))
        return RESET_PANEL;
    if (g_current_window == (void *)dialog_part_of(game_window_at(RESET_SMALL_MAP_PLACE)))
        return RESET_SMALL_MAP;
    return 0;
}

static void run_MainWin_ResetWindows_cases(void)
{
    ReportWin *report = (ReportWin *)(main_window_to_reset + RESET_REPORT_PLACE);
    PediaWin *pedia = (PediaWin *)(main_window_to_reset + RESET_PEDIA_PLACE);

    while (read_system_case()) {
        __builtin_memset(main_window_to_reset, 0, sizeof main_window_to_reset);
        set_up_window_to_reset(RESET_MAP_PLACE, MAIN_MAP_WINDOW, 1);
        set_up_window_to_reset(RESET_PANEL_PLACE, MAIN_PANEL_WINDOW, 0);
        set_up_window_to_reset(RESET_SMALL_MAP_PLACE, MAIN_SMALL_MAP_WINDOW, 1);
        report->kind = REPORT_SHOWN;
        report->modal = (unsigned char)given.long_number;
        dialog_part_of(report)->running = 1;
        dialog_part_of(report)->win = (void *)MAIN_REPORT_WINDOW;
        pedia->modal = given.disabled;
        dialog_part_of(pedia)->win = (void *)MAIN_PEDIA_WINDOW;
        fill_with_pattern(&g_main_win, sizeof g_main_win, 47);
        ((Screen *)&g_main_win)->win = (void *)given.window;
        ((EventWin *)&g_main_win)->menu = (void *)&g_menu_owner;
        g_modal_win = (EventWin *)MODAL_WINDOW_MARK;
        g_cursor_x = given.numbers[0];
        g_cursor_y = given.numbers[1];
        g_game.game_flags = given.numbers[2];
        g_map_center_x = 0;
        g_map_center_y = 0;
        g_current_window = 0;
        MainWin_ResetWindows((MainWin *)main_window_to_reset);
        write_system_answer_with_pair(window_reset_last() * 0x10000 + (u16)g_game.game_flags,
                                      g_map_center_x, g_map_center_y);
    }
}

/* LogWindow_ctor, LogWindow_dtor: making and letting go of the sink for warnings, every
 * byte of which held the same byte before.
 * case:   that byte
 * answer: the object's bytes */
extern void make_log_window(void *log, char *name) __asm__("_ZN9LogWindowC1EPc");
extern void unmake_log_window(void *log) __asm__("_ZN9LogWindowD1Ev");
static char log_window_name[] = "log";
static void make_named_log_window(void *log) { make_log_window(log, log_window_name); }
#define LOG_WINDOW_RUNNER(routine, run) \
    static void run_##routine##_cases(void) \
    { \
        unsigned char before; \
        short log; \
\
        while (read_exactly(&before, 1)) { \
            __builtin_memset(&log, before, sizeof log); \
            run(&log); \
            write_exactly(&log, sizeof log); \
        } \
    }
LOG_WINDOW_RUNNER(LogWindow_ctor, make_named_log_window)
LOG_WINDOW_RUNNER(LogWindow_dtor, unmake_log_window)

/* PediaWin_ctor: as ColChild_ctor_1008_e67b, for the encyclopedia window. The answer adds,
 * before the count of other bytes changed, its image button, its scroll bar as the class
 * holds it, the port its list is drawn on without the pointer to its class's routines,
 * its list, and the numbers and marks that follow, as the class holds them.
 *
 * PediaWin_dtor: as EuropeWin_dtor, for the encyclopedia window with an empty list and the
 * count of its entries 7, whose controls in the order the object holds them are the button
 * that makes it small, the image button and the scroll bar. The answer's pair is the
 * count of entries afterwards. */
#define PEDIA_WINDOW_BYTES 0x85a
#define PEDIA_WINDOW_CLOSE_BUTTON 0x77c
#define PEDIA_WINDOW_CONTROLS 3
#define PEDIA_WINDOW_COUNT 0x84e
#define PEDIA_ENTRIES_BEFORE_ENDING 7
#define PEDIA_LIST_SURFACE 0x0b0b0008
static unsigned char pedia_window_object[PEDIA_WINDOW_BYTES] __attribute__((aligned(4)));
extern void make_pedia_window(void *window) __asm__("_ZN8PediaWinC1Ev");
extern void unmake_pedia_window(void *window) __asm__("_ZN8PediaWinD1Ev");

static void write_pedia_window_parts(const void *close_button, int count)
{
    const SImageButton *button = (const SImageButton *)close_button;
    const SScrollBar *scroll_bar = (const SScrollBar *)(button + 1);
    const GRPort *list_port = (const GRPort *)(scroll_bar + 1);
    const char *list = (const char *)(list_port + 1);

    write_image_button(button);
    write_exactly(scroll_bar, sizeof *scroll_bar);
    write_picture(list_port, sizeof *list_port);
    write_exactly(list, (const char *)close_button + count - list);
}

CHILD_WINDOW_MAKING_RUNNER(PediaWin_ctor, pedia_window_object, make_pedia_window,
                           PEDIA_WINDOW_CLOSE_BUTTON,
                           PEDIA_WINDOW_BYTES - PEDIA_WINDOW_CLOSE_BUTTON,
                           write_pedia_window_parts)

static void run_PediaWin_dtor_cases(void)
{
    ColChild *child = (ColChild *)pedia_window_object;
    SImageButton *close_button =
        (SImageButton *)(pedia_window_object + PEDIA_WINDOW_CLOSE_BUTTON);
    SScrollBar *scroll_bar = (SScrollBar *)(close_button + 1);
    GRPort *list_port = (GRPort *)(scroll_bar + 1);
    i16 *count = (i16 *)(pedia_window_object + PEDIA_WINDOW_COUNT);
    DlgControl *controls[PEDIA_WINDOW_CONTROLS];

    controls[0] = (DlgControl *)child->btn;
    controls[1] = (DlgControl *)close_button;
    controls[2] = (DlgControl *)scroll_bar;
    while (read_system_case()) {
        set_child_window_to_end(child, sizeof pedia_window_object);
        link_controls_to_end(controls, PEDIA_WINDOW_CONTROLS);
        give_image_button_picture_surfaces(close_button);
        list_port->win = (void *)PEDIA_LIST_SURFACE;
        *count = PEDIA_ENTRIES_BEFORE_ENDING;
        unmake_pedia_window(pedia_window_object);
        write_system_answer_with_pair(first_control_ended(child, controls, PEDIA_WINDOW_CONTROLS),
                                      *count, 0);
    }
}

/* SetDifficulty_ctor, SetNations_ctor, Customize_ctor: making a window object that asks
 * the player to choose before a game, every byte of which held the same byte before.
 * case:   that byte
 * answer: the game window's parts as above; the buttons that accept and cancel, as the
 *         class holds them; the picture without the pointer to its class's routines; how
 *         many of the object's other bytes changed (16-bit)
 *
 * SetDifficulty_dtor, SetNations_dtor, Customize_dtor: as a system case, on such an object
 * whose game window is the game window's above, and whose buttons, the accepting one first
 * in the window's list of controls and then the cancelling one, are in the window when the
 * second number given is not nought and in no window otherwise. The accepting button has
 * the first number given as its handle and the third as its id; the cancelling one the
 * handle given and the id after it. The answer's number is which is the window's first
 * control afterwards: none, the accepting button, the cancelling one, or another. */
#define SET_DIFFICULTY_BYTES 0x15e
#define SET_DIFFICULTY_ACCEPT_BUTTON 0xf0
#define SET_NATIONS_BYTES 0x156
#define SET_NATIONS_ACCEPT_BUTTON 0xe8
#define CUSTOMIZE_BYTES 0x1a4
#define CUSTOMIZE_ACCEPT_BUTTON 0x134
#define CHOICE_PICTURE_SURFACE 0x0b0b0004
static unsigned char choice_window_object[CUSTOMIZE_BYTES] __attribute__((aligned(4)));
extern void make_difficulty_window(void *window) __asm__("_ZN13SetDifficultyC1Ev");
extern void unmake_difficulty_window(void *window) __asm__("_ZN13SetDifficultyD1Ev");
extern void make_nations_window(void *window) __asm__("_ZN10SetNationsC1Ev");
extern void unmake_nations_window(void *window) __asm__("_ZN10SetNationsD1Ev");
extern void make_customize_window(void *window) __asm__("_ZN9CustomizeC1Ev");
extern void unmake_customize_window(void *window) __asm__("_ZN9CustomizeD1Ev");

static void run_choice_window_making_cases(void (*make)(void *), int object_bytes,
                                           int accept_button)
{
    const int picture = accept_button + 2 * sizeof(SButton);
    const int picture_end = picture + sizeof(GRPort);
    unsigned char before;

    while (read_exactly(&before, 1)) {
        __builtin_memset(choice_window_object, before, object_bytes);
        make(choice_window_object);
        write_game_window_parts((GameWin *)choice_window_object, before);
        write_exactly(choice_window_object + accept_button, 2 * sizeof(SButton));
        write_picture(choice_window_object + picture, sizeof(GRPort));
        write_i16(bytes_unlike(choice_window_object + sizeof(GameWin),
                               accept_button - sizeof(GameWin), before)
                  + bytes_unlike(choice_window_object + picture_end, object_bytes - picture_end,
                                 before));
    }
}

static void run_choice_window_ending_cases(void (*unmake)(void *), int object_bytes,
                                           int accept_button)
{
    GameWin *window = (GameWin *)choice_window_object;
    DialogWin *dialog = (DialogWin *)window->dialog;
    SButton *accept = (SButton *)(choice_window_object + accept_button);
    SButton *cancel = accept + 1;
    GRPort *picture = (GRPort *)(cancel + 1);
    struct DlgControl *first;

    while (read_system_case()) {
        __builtin_memset(choice_window_object, 0, object_bytes);
        *window = game_window;
        *dialog = window_object;
        dialog->first_ctl = (struct DlgControl *)accept;
        accept->next = (struct DlgControl *)cancel;
        accept->hwnd = given.numbers[0];
        accept->id = given.numbers[2];
        cancel->hwnd = given.handle;
        cancel->id = given.numbers[2] + 1;
        accept->win = cancel->win = given.numbers[1] != 0 ? (void *)dialog : 0;
        picture->win = (void *)CHOICE_PICTURE_SURFACE;
        unmake(choice_window_object);
        window_object = *dialog;
        first = window_object.first_ctl;
        write_system_answer(first == 0                              ? 0
                            : first == (struct DlgControl *)accept ? 1
                            : first == (struct DlgControl *)cancel ? 2
                                                                    : 3);
    }
}

static void run_SetDifficulty_ctor_cases(void)
{
    run_choice_window_making_cases(make_difficulty_window, SET_DIFFICULTY_BYTES,
                                   SET_DIFFICULTY_ACCEPT_BUTTON);
}
static void run_SetNations_ctor_cases(void)
{
    run_choice_window_making_cases(make_nations_window, SET_NATIONS_BYTES,
                                   SET_NATIONS_ACCEPT_BUTTON);
}
static void run_Customize_ctor_cases(void)
{
    run_choice_window_making_cases(make_customize_window, CUSTOMIZE_BYTES,
                                   CUSTOMIZE_ACCEPT_BUTTON);
}
static void run_SetDifficulty_dtor_cases(void)
{
    run_choice_window_ending_cases(unmake_difficulty_window, SET_DIFFICULTY_BYTES,
                                   SET_DIFFICULTY_ACCEPT_BUTTON);
}
static void run_SetNations_dtor_cases(void)
{
    run_choice_window_ending_cases(unmake_nations_window, SET_NATIONS_BYTES,
                                   SET_NATIONS_ACCEPT_BUTTON);
}
static void run_Customize_dtor_cases(void)
{
    run_choice_window_ending_cases(unmake_customize_window, CUSTOMIZE_BYTES,
                                   CUSTOMIZE_ACCEPT_BUTTON);
}

/* SuperWin_ctor_1020_ac8d: making a window object that shows a picture over the desktop,
 * every byte of which held the same byte before.
 * case:   that byte
 * answer: the game window's parts as above; the parts of the window as large as the
 *         desktop, as an event window's above; how many bytes of that window's fields and
 *         of the colours the port does not keep changed (16-bit) */
extern void make_super_window(void *window) __asm__("_ZN8SuperWinC1Ev");
static void run_SuperWin_ctor_1020_ac8d_cases(void)
{
    unsigned char before;
    DialogWin *backdrop = (DialogWin *)super_window.win;

    while (read_exactly(&before, 1)) {
        __builtin_memset(&super_window, before, sizeof super_window);
        make_super_window(&super_window);
        write_game_window_parts((GameWin *)super_window.gamewin, before);
        write_event_window_parts(backdrop);
        write_i16(event_window_unkept_bytes_changed(backdrop, before)
                  + bytes_unlike(super_window.palette, sizeof super_window.palette, before));
    }
}

WINDOW_RUNNER(dialog_dispose_window_1020_af04)
WINDOW_RUNNER(dialog_dispose_window_1040_b09c)
WINDOW_RUNNER(dialog_dispose_window_1048_e895)
WINDOW_RUNNER(dialog_dispose_window_1058_c529)
WINDOW_RUNNER(dialog_dispose_window_1060_6c08)
WINDOW_AREA_RUNNER(port_validate_rect)
WINDOW_AREA_RUNNER(port_validate_rect_1008_eba9)
WINDOW_AREA_RUNNER(port_validate_rect_1010_3157)
WINDOW_AREA_RUNNER(port_validate_rect_1010_edab)
WINDOW_AREA_RUNNER(port_validate_rect_1020_b0df)
WINDOW_AREA_RUNNER(port_validate_rect_1030_ed3c)
WINDOW_AREA_RUNNER(port_validate_rect_1038_8b15)
WINDOW_AREA_RUNNER(port_validate_rect_1038_e582)
WINDOW_AREA_RUNNER(port_validate_rect_1040_b27d)
WINDOW_AREA_RUNNER(port_validate_rect_1050_94d4)
WINDOW_AREA_RUNNER(port_validate_rect_1058_c6c1)
WINDOW_AREA_RUNNER(port_validate_rect_1060_6b4e)
WINDOW_AREA_RUNNER(port_validate_rect_1060_b0a8)
WINDOW_RUNNER(win_center_1038_8837)
WINDOW_RUNNER(win_center_1058_c020)
WINDOW_RUNNER(win_center_1060_85fe)
WINDOW_RUNNER(win_disable_1008_d766)
WINDOW_RUNNER(win_enable_1008_d809)
WINDOW_RUNNER(win_enable_1060_6798)
WINDOW_NUMBER_RUNNER(win_set_back_color_1008_d60e)
WINDOW_NUMBER_RUNNER(win_set_back_color_1010_2978)
WINDOW_NUMBER_RUNNER(win_set_back_color_1048_e152)
WINDOW_NUMBER_RUNNER(win_set_back_color_1050_8f5c)
WINDOW_NUMBER_RUNNER(win_set_back_color_1060_85da)
WINDOW_TITLE_RUNNER(win_set_title)
FONT_TEXT_RUNNER(MSGetTextLength_1050_8391)
FONT_TEXT_RUNNER(MSGetTextLength_1058_be29)
FONT_ANSWERING_RUNNER(MSGetLineHeight_1050_834b)
FONT_TEXT_RUNNER(MSGetTextLength_1010_e2d2)
WINDOW_ANSWERING_RUNNER(MSIsWindowMinimized_of_1048_d8ad)
LEFT_BUTTON_RUNNER(Screen_LButtonPressed)
BUTTON_RUNNER(ctl_flag_clear)
SCREEN_ANSWERING_RUNNER(ColChild_IsSmallDesktop)
MENU_ITEM_RUNNER(MSEnableItem_1048_e2dd)
FONT_TEXT_RUNNER(MSGetTextLength_1060_6977)
CONTROL_RUNNER(MSHideControl_1010_e54d)
CONTROL_RUNNER(MSHideControl_1060_669f)
CONTROL_RUNNER(MSShowControl_1010_e574)
BUTTON_RUNNER(ctl_flag_set)
WINDOW_NUMBER_RUNNER(win_set_icon_1060_61b9)
CONTROL_RUNNER(MSShowControl_1050_8459)
WINDOW_PAIR_RUNNER(get_mouse_pos_for)
WINDOW_NUMBER_RUNNER(win_set_icon_1058_b9ab)
MENU_TWO_NUMBERS_RUNNER(MSDeleteMenuItem_1008_d791)
MENU_TWO_NUMBERS_RUNNER(MSDeleteMenuItem_1048_e2bb)
/* The first two words are never read. */
GIVING_NOTHING_RUNNER(MSDeleteMenu_1060_8ff9, given.numbers[0], given.numbers[1], menu.hmenu,
                      given.numbers[2])
/* The first argument is never read. */
GIVING_NOTHING_RUNNER(menu_append_item, 0, menu.hmenu, given.numbers[0], given.title)
GIVING_NOTHING_RUNNER(submenu_append_item, &menu, given.numbers[0], given.numbers[1],
                      given.title, given.numbers[2])
MENU_ITEM_RUNNER(MSEnableItem_1008_cec2)
FONT_TEXT_RUNNER(MSGetTextLength_1038_8713)
FONT_TEXT_RUNNER(MSGetTextLength_1040_44a9)
FONT_TEXT_RUNNER(MSGetTextLength_1040_a8dd)
FONT_TEXT_RUNNER(MSGetTextLength_1048_dc4e)
WINDOW_ANSWERING_RUNNER(MSIsWindowMinimized_of_1060_67e4)
CONTROL_RUNNER(MSShowControl_1058_c26f)
CONTROL_RUNNER(MSShowControl_1060_68a5)
SCREEN_ANSWERING_RUNNER(Screen_ShiftKeyPressed)
WINDOW_PAIR_RUNNER(get_mouse_pos_for_1050_8f2b)
WINDOW_PAIR_RUNNER(scroll_get_range_ex_1060_adea)
WINDOW_PAIR_RUNNER(scroll_get_range_ex_1060_ae1d)
MENU_ANSWERING_RUNNER(submenu_of_1038_e55f)
MENU_ANSWERING_RUNNER(submenu_of_1048_e8c1)
MENU_ANSWERING_RUNNER(submenu_of_1060_a938)
WINDOW_NUMBER_RUNNER(win_set_drag_height_1048_d714)
WINDOW_NUMBER_RUNNER(win_set_drag_height_1058_bb82)
WINDOW_NUMBER_RUNNER(win_set_icon_1038_e196)
WINDOW_NUMBER_RUNNER(win_set_icon_1048_e191)
RIGHT_BUTTON_RUNNER(Screen_RButtonPressed)
ANSWERING_RUNNER(is_ctrl_held)
LIST_RUNNER(list_hide_items)
ANSWERING_RUNNER(pump_messages_syskey)
ANSWERING_RUNNER(shift_key)
SCREEN_ANSWERING_RUNNER(Screen_LButtonDownNow)
ANSWERING_RUNNER(mouse_right_down_1060_a830)
WINDOW_ANSWERING_RUNNER(MSIsWindowMaximized_of)
WINDOW_RUNNER(MSMaximizeWindow_of)
WINDOW_RUNNER(MSRestoreWindow_of)
WINDOW_AREA_RUNNER(win_move_to_rect)
WINDOW_GIVING_AREA_RUNNER(MSGetSizeParent_of)
WINDOW_GIVING_AREA_RUNNER(MSGetWinSize_of_1048_e1d6)
WINDOW_TWO_NUMBERS_RUNNER(MSSetCursor_of)
WINDOW_NUMBER_RUNNER(win_load_cursor)
MENU_TEXT_RUNNER(MSModifyMenu_1048_e300)
CONTROL_TWO_NUMBERS_RUNNER(MSSetSBRange)
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen)
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen_1008_e5b8)
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen_1010_2f5a)
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen_1010_e6a4)
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen_1020_ae42)
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen_1030_e699)
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen_1038_888e)
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen_1038_e38f)
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen_1040_af03)
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen_1050_8bfa)
GIVING_NOTHING_RUNNER(DrawKingo, &game_window, given.numbers[0])
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen_1058_c340)
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen_1060_631c)
GAME_WINDOW_AREA_RUNNER(copy_rect_to_screen_1060_afe6)
GAME_WINDOW_RUNNER(copy_all_to_screen_1008_db30)
GAME_WINDOW_RUNNER(copy_all_to_screen_1010_2c4d)
GAME_WINDOW_RUNNER(copy_all_to_screen_1010_e3e6)
GAME_WINDOW_RUNNER(copy_all_to_screen_1020_abf0)
GAME_WINDOW_RUNNER(copy_all_to_screen_1030_e504)
GAME_WINDOW_RUNNER(copy_all_to_screen_1038_8819)
GAME_WINDOW_RUNNER(copy_all_to_screen_1038_e428)
GAME_WINDOW_RUNNER(copy_all_to_screen_1040_abe0)
GAME_WINDOW_RUNNER(copy_all_to_screen_1048_dd24)
GAME_WINDOW_RUNNER(copy_all_to_screen_1050_843b)
GAME_WINDOW_RUNNER(copy_all_to_screen_1058_c1bf)
GAME_WINDOW_RUNNER(copy_all_to_screen_1060_610c)
GAME_WINDOW_RUNNER(copy_all_to_screen_1060_ae72)
FOCUS_RUNNER(controls_invalidate)
FOCUS_RUNNER(win_show_and_focus_1008_dbda)
FOCUS_RUNNER(win_show_and_focus_1010_2e7f)
FOCUS_RUNNER(win_show_and_focus_1010_e4ff)
FOCUS_RUNNER(win_show_and_focus_1010_ecec)
FOCUS_RUNNER(win_show_and_focus_1020_aedb)
FOCUS_RUNNER(win_show_and_focus_1030_ecf6)
FOCUS_RUNNER(win_show_and_focus_1038_8aec)
FOCUS_RUNNER(win_show_and_focus_1038_e279)
FOCUS_RUNNER(win_show_and_focus_1040_ac70)
FOCUS_RUNNER(win_show_and_focus_1040_b052)
FOCUS_RUNNER(win_show_and_focus_1048_d8f7)
FOCUS_RUNNER(win_show_and_focus_1048_e7ca)
FOCUS_RUNNER(win_show_and_focus_1050_911f)
FOCUS_RUNNER(win_show_and_focus_1050_94ab)
FOCUS_RUNNER(win_show_and_focus_1058_bc47)
FOCUS_RUNNER(win_show_and_focus_1058_c4df)
FOCUS_RUNNER(win_show_and_focus_1060_6b25)
FOCUS_RUNNER(win_show_and_focus_1060_8ae2)
FOCUS_RUNNER(win_take_focus)
GAME_WINDOW_FOCUS_RUNNER(show_window_1008_d117)
GAME_WINDOW_FOCUS_RUNNER(show_window_1010_2af0)
GAME_WINDOW_FOCUS_RUNNER(show_window_1010_e404)
GAME_WINDOW_FOCUS_RUNNER(show_window_1020_ac0e)
GAME_WINDOW_FOCUS_RUNNER(show_window_1030_e611)
GAME_WINDOW_FOCUS_RUNNER(show_window_1038_885c)
GAME_WINDOW_FOCUS_RUNNER(show_window_1040_a79d)
GAME_WINDOW_FOCUS_RUNNER(show_window_1048_dd42)
GAME_WINDOW_FOCUS_RUNNER(show_window_1050_8bc8)
GAME_WINDOW_FOCUS_RUNNER(show_window_1058_bc28)
GAME_WINDOW_FOCUS_RUNNER(show_window_1060_612a)
GAME_WINDOW_FOCUS_RUNNER(show_window_1060_87b1)
SILENT_RUNNER(FreezeMenus)
POPUP_ANSWERING_RUNNER(Popup_edit_y_size)
POPUP_ANSWERING_RUNNER(Popup_button_y_size)
POPUP_TEXT_ANSWERING_RUNNER(Popup_button_x_size)
CONTROL_PLACE_RUNNER(ctl_move)
SCROLL_BAR_PLACE_RUNNER(MSSetSBValue)
WINDOW_TWO_NUMBERS_RUNNER(win_set_client_size_1060_aecf)
WINDOW_CURSOR_RUNNER(win_set_cursor_1038_e30a)
WINDOW_ANSWERING_RUNNER(win_client_height_1048_e5aa)
WINDOW_ANSWERING_RUNNER(win_client_width_1048_e585)
WINDOW_RUNNER(win_minimize_of)
WINDOW_TWO_NUMBERS_RUNNER(win_move_to_1048_d7e4)
WINDOW_RUNNER(port_set_capture)
WINDOW_RUNNER(port_release_capture)
EVENT_WINDOW_WITH_MENU_RUNNER(win_redraw_menu_bar)
EVENT_WINDOW_WITH_MENU_RUNNER(win_redraw_menu_bar_1008_d7b3)
MENU_INIT_RUNNER(menu_init)
CURSOR_LOAD_RUNNER(cursor_load)
MENU_INSERT_RUNNER(menu_insert_1048_e260)
MENU_INSERT_NEXT_ID_RUNNER(menu_insert_auto)
TRACK_FIRST_SUBMENU_RUNNER(track_popup_submenu)
TRACK_SUBMENU_RUNNER(track_popup_submenu_1038_e2b5)
WINDOW_CURSOR_NOW_RUNNER(win_set_cursor_1060_6275)
WINDOW_PALETTE_RUNNER(win_select_palette_1060_b07f)
CONTROL_NUMBER_RUNNER(MSSetEBLimit)
CONTROL_PAIR_RUNNER(ctl_get_scroll_range)
EVENT_WINDOW_MENU_RUNNER(eventwin_set_menu)
POPUP_ANSWERING_RUNNER(Popup_item_y_size)

/* The popup starts with no font and with ROW_HEIGHT_UNSET for its items' height.
 * answer: the items' height afterwards, or FONT_NOT_SET when the popup does not write with
 * the case's font. */
#define ROW_HEIGHT_UNSET 0x5a5a
#define FONT_NOT_SET (-0x5a5b)
static void run_Popup_set_font_cases(void)
{
    while (read_system_case()) {
        popup.font = 0;
        popup.row_h = ROW_HEIGHT_UNSET;
        Popup_set_font(&popup, &font);
        write_system_answer(popup.font == &font ? popup.row_h : FONT_NOT_SET);
    }
}
FOCUS_RUNNER(DialogWin_SetDefaultControlFocus)

/* Popup_clear
 * case:   the popup font's handle and height (16-bit each); the line height the system
 *         answers (32-bit); the popup text, highlight, third and fourth colours (one byte
 *         each)
 * answer: every field the routine sets, as 16-bit numbers in the order below, a pointer as
 *         whether it is set; then the fields it leaves, the row height it sizes for the
 *         font, and how many calls on the system were made (one byte). The popup starts
 *         with every byte POPUP_BEFORE_CLEARING, so that every pointer is set.
 * Left out: the pointer to the destination port, and the fields at 0x98, 0x9c and 0x35c,
 *         which no routine reads. */
#define POPUP_BEFORE_CLEARING 0x5a

struct popup_clear_case {
    i16 font_handle;
    i16 font_height;
    far_ref line_height;
    unsigned char colours[4];
} __attribute__((packed));

static void write_set(const void *pointer) { write_i16(pointer != 0); }

/* Every field Popup_clear sets, as 16-bit numbers, a pointer as whether it is set; then the
 * fields it leaves and the row height it sizes for the font. */
static void write_cleared_popup(void)
{
    write_set(popup.win);
    write_i16(popup.framed);
    write_i16(popup.font == &font);
    write_i16(popup.n_lines);
    write_i16(popup.n_edits);
    write_i16(popup.n_items);
    write_i16(popup.n_sprites);
    write_i16(popup.n_buttons);
    write_i16(popup.n_extra);
    write_i16(popup.flags);
    write_i16(popup.pos_x);
    write_i16(popup.pos_y);
    write_i16(popup.org_x);
    write_i16(popup.org_y);
    write_i16(popup.box_w);
    write_i16(popup.box_h);
    write_i16(popup.win_x);
    write_i16(popup.win_y);
    write_i16(popup.win_w);
    write_i16(popup.win_h);
    write_i16(popup.box_x);
    write_i16(popup.box_y);
    write_i16(popup.req_x);
    write_i16(popup.req_y);
    write_i16(popup.min_height);
    write_i16(popup.label_w);
    write_i16(popup.text_color);
    write_i16(popup.hilite_color);
    write_i16(popup.f94);
    write_i16(popup.item_w);
    write_i16(popup.width);
    write_i16(popup.sprite_w);
    write_i16(popup.edit_w);
    write_set(popup.sel_item);
    write_set(popup.first_sprite);
    write_set(popup.items);
    write_set(popup.last_item);
    write_set(popup.lines);
    write_set(popup.sprites);
    write_set(popup.edit_items);
    write_i16(popup.pad_y);
    write_i16(popup.pad_x);
    write_i16(popup.gap_y);
    write_i16(popup.gap_x);
    write_i16(popup.item_margin);
    write_i16(popup.cols);
    write_set(popup.title);
    write_set(popup.radios);
    write_set(popup.edit_boxes);
    write_set(popup.regions);
    write_set(popup.checks);
    write_set(popup.buttons);
    write_set(popup.listbox);
    write_set((void *)popup.draw_sprite);
    write_set((void *)popup.on_click);
    write_i16(popup.result);
    write_i16(popup.extra_button);
    write_set(popup.cur_sprite);
    write_i16(popup.list_w);
    write_i16(popup.list_h);
    write_i16(popup.list_rows);
    write_i16(popup.text_x);
    write_i16(popup.text_y);
    write_i16(popup.row_h);
}

static void run_Popup_clear_cases(void)
{
    struct popup_clear_case clearing;

    while (read_exactly(&clearing, sizeof clearing)) {
        __builtin_memset(&popup, POPUP_BEFORE_CLEARING, sizeof popup);
        font.hfont = clearing.font_handle;
        font.height = clearing.font_height;
        g_popup_font = &font;
        given.system_answer = clearing.line_height;
        g_popup_text_color = clearing.colours[0];
        g_popup_hilite_color = clearing.colours[1];
        g_popup_m2 = clearing.colours[2];
        g_popup_m3 = clearing.colours[3];
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        Popup_clear(&popup);
        write_cleared_popup();
        write_exactly(&calls_made, 1);
    }
}

/* Popup_ctor, called through its C++ name
 * case:   the size of the popup's block (16-bit); the popup font's handle and height
 *         (16-bit each); the line height the system answers (32-bit); the popup text,
 *         highlight, third and fourth colours (one byte each)
 * answer: the cleared popup as Popup_clear's runner writes it; the block's kind, whether it
 *         owns its handle, has one and is locked (one byte each), what is handed out, its
 *         size and what is left (16-bit each); the saved port's bytes after its class
 *         pointer; the portrait's and the tile's bounds and areas; how many calls on the
 *         system were made (one byte) and the calls. The popup starts with every byte
 *         POPUP_BEFORE_CLEARING.
 * Left out: the pictures' hot spots, scales, keys, handles and bits, which the port's
 *         pictures do not hold. */
extern void make_popup(Popup *popup, int size) __asm__("_ZN5PopupC1Ei");

struct popup_ctor_case {
    u16 size;
    struct popup_clear_case clearing;
} __attribute__((packed));

static void write_picture_areas(const Sprite *picture)
{
    write_exactly(&picture->bounds, sizeof picture->bounds);
    write_exactly(&picture->area, sizeof picture->area);
}

/* The popup's block: its kind, whether it owns its handle, has one and is locked (one byte
 * each), what is handed out, its size and what is left (16-bit each). */
static void write_popup_arena(void)
{
    unsigned char arena[4];

    arena[0] = popup.arena.kind;
    arena[1] = (unsigned char)popup.arena.owns_handle;
    arena[2] = popup.arena.handle != 0;
    arena[3] = popup.arena.ptr != 0;
    write_exactly(arena, sizeof arena);
    write_i16(popup.arena.used);
    write_i16(popup.arena.size);
    write_i16(popup.arena.avail);
}

static void run_Popup_ctor_cases(void)
{
    struct popup_ctor_case making;

    while (read_exactly(&making, sizeof making)) {
        __builtin_memset(&popup, POPUP_BEFORE_CLEARING, sizeof popup);
        font.hfont = making.clearing.font_handle;
        font.height = making.clearing.font_height;
        g_popup_font = &font;
        given.system_answer = making.clearing.line_height;
        g_popup_text_color = making.clearing.colours[0];
        g_popup_hilite_color = making.clearing.colours[1];
        g_popup_m2 = making.clearing.colours[2];
        g_popup_m3 = making.clearing.colours[3];
        made_ports_get_rows = 0;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        make_popup(&popup, making.size);
        write_cleared_popup();
        write_popup_arena();
        write_exactly((char *)&popup.port + sizeof popup.port.vptr,
            sizeof popup.port - sizeof popup.port.vptr);
        write_picture_areas(&popup.portrait);
        write_picture_areas(&popup.tile);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* Popup_init
 * case:   as for Popup_make_controls; whether the popup was shown, its window and controls
 *         made and its flags marking it drawn; whether it is given GIVEN_POPUP_WINDOW;
 *         whether it is given an area, and the area's edges; the flags it is given; the
 *         popup font's handle and height (16-bit each); the popup text, highlight, third and
 *         fourth colours (one byte each); the answer the popup holds before (16-bit)
 * answer: the popup as Popup_clear's runner writes it; whether its window is the one it was
 *         given and whether it is the current popup (16-bit each); for a popup shown, its
 *         block as Popup_ctor's runner writes it; how many calls on the system were made
 *         (one byte) and the calls.
 * Left out: the port it is given, which nothing reads, and the block of a popup not shown,
 *         which the routine leaves and whose records this oracle's 32-bit int lays out
 *         wider than the game's.
 *
 * Popup_dtor, called through its C++ name
 * case:   as for Popup_init, whose window, area, flags and answer before it are not used;
 *         the window popups open over takes no input before
 * answer: the popup as Popup_init's runner writes it; its block's kind, whether it owns
 *         its handle and is locked (one byte each), what is handed out, its size and what is
 *         left; whether the window popups open over takes no input (16-bit each); how many
 *         calls on the system were made (one byte) and the calls.
 * Left out: the block's handle, left as it was, as heap_destroy's runner says. */
extern void Popup_init(Popup *popup, GameWin *win, GRPort *port, RECT *r, int kind);
extern void destroy_popup(Popup *popup) __asm__("_ZN5PopupD1Ev");

#define GIVEN_POPUP_WINDOW ((GameWin *)0x0e0e0e00)
#define DRAWN_POPUP 0x20

struct popup_init_case {
    i16 shown;
    i16 given_window;
    i16 given_area;
    RECT area;
    i16 kind;
    i16 font_handle;
    i16 font_height;
    unsigned char colours[4];
    i16 answer_before;
} __attribute__((packed));

/* Gives each case's popup to `finish`, which runs the routine and writes what the routine
 * makes beyond the popup's fields. */
static void run_started_popup_cases(void (*finish)(const struct popup_init_case *starting,
                                                   GameWin *window))
{
    struct popup_script script;
    struct size_layout layout;
    i16 more_items;
    struct popup_init_case starting;
    GameWin *window;
    int step;

    picture_width_of = frame_picture_width;
    picture_height_of = frame_picture_height;
    while (read_popup_script(&script) && read_exactly(&layout, sizeof layout)
           && read_exactly(&more_items, sizeof more_items)
           && read_exactly(&starting, sizeof starting)) {
        for (step = 0; step < SCRIPT_STEPS; step++)
            run_popup_step(&script.steps[step]);
        set_up_sized_popup(&layout);
        for (step = 0; step < more_items; step++)
            Popup_item(&popup, MORE_ITEM_TEXT, FIRST_MORE_ITEM_ID + step);
        Popup_compute_size(&popup);
        __builtin_memset(&g_main_win, 0, sizeof g_main_win);
        ((Screen *)&g_main_win)->win = (void *)MADE_CONTROLS_OWNER;
        g_backdrop_win = 0;
        g_popup_owner = (EventWin *)&g_main_win;
        popup.win = 0;
        g_cur_dialog = 0;
        if (starting.shown) {
            Popup_make_window(&popup);
            init_button_listener = note_button_made;
            Popup_make_controls(&popup);
            init_button_listener = 0;
            number_control_windows();
            popup.flags |= DRAWN_POPUP;
        }
        font.hfont = starting.font_handle;
        font.height = starting.font_height;
        g_popup_font = &font;
        g_popup_text_color = starting.colours[0];
        g_popup_hilite_color = starting.colours[1];
        g_popup_m2 = starting.colours[2];
        g_popup_m3 = starting.colours[3];
        window = starting.given_window ? GIVEN_POPUP_WINDOW : 0;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        unlocks_asked = 0;
        heap_block_unlocks_asked = 0;
        finish(&starting, window);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
        g_cur_dialog = 0;
        popup.win = 0;
        width_of_a_letter = 0;
    }
    picture_width_of = 0;
    picture_height_of = 0;
}

static void write_started_popup(GameWin *window)
{
    write_cleared_popup();
    write_i16(popup.win == window);
    write_i16(g_cur_dialog == &popup);
}

static void start_popup(const struct popup_init_case *starting, GameWin *window)
{
    RECT area = starting->area;

    popup.result = starting->answer_before;
    Popup_init(&popup, window, 0, starting->given_area ? &area : 0, starting->kind);
    write_started_popup(window);
    if (starting->shown)
        write_popup_arena();
}

static void destroy_started_popup(const struct popup_init_case *starting, GameWin *window)
{
    unsigned char block[3];

    (void)starting;
    (void)window;
    ((Screen *)&g_main_win)->disabled = 1;

    destroy_popup(&popup);
    write_started_popup(0);
    block[0] = popup.arena.kind;
    block[1] = (unsigned char)popup.arena.owns_handle;
    block[2] = popup.arena.ptr != 0;
    write_exactly(block, sizeof block);
    write_i16(popup.arena.used);
    write_i16(popup.arena.size);
    write_i16(popup.arena.avail);
    write_i16(((Screen *)&g_main_win)->disabled);
}

static void run_Popup_init_cases(void) { run_started_popup_cases(start_popup); }
static void run_Popup_dtor_cases(void) { run_started_popup_cases(destroy_started_popup); }

/* popup_setup_plain_1008_ce18 and popup_setup_plain_1048_e387
 * case:   as for Popup_init, whose window, area and flags are not used
 * answer: as for Popup_init, the popup given no window */
#define POPUP_SETUP_PLAIN_RUNNER(routine)                                                       \
    extern void routine(void *popup);                                                          \
    static void start_popup_through_##routine(const struct popup_init_case *starting,          \
                                              GameWin *window)                                 \
    {                                                                                          \
        (void)window;                                                                          \
        popup.result = starting->answer_before;                                                \
        routine(&popup);                                                                       \
        write_started_popup(0);                                                                \
        if (starting->shown)                                                                   \
            write_popup_arena();                                                               \
    }                                                                                          \
    static void run_##routine##_cases(void)                                                    \
    {                                                                                          \
        run_started_popup_cases(start_popup_through_##routine);                                \
    }
POPUP_SETUP_PLAIN_RUNNER(popup_setup_plain_1008_ce18)
POPUP_SETUP_PLAIN_RUNNER(popup_setup_plain_1048_e387)

/* Popup_start
 * The texts of START_TEXTS are served by name; the name slots hold "Slot 0" to "Slot 6";
 * digits are classed as the 1995 runtime classes them.
 * case:   as for Popup_item, whose steps fill the popup before; which of start_text_names
 *         is asked for, the item chosen and which of typed_texts is given, -1 for none
 *         (16-bit each); whether the popup is given GIVEN_POPUP_WINDOW and an area, and
 *         the area's edges; the flags it is given; the popup font's and the small font's
 *         handle and height (16-bit each)
 * answer: what the routine gives (16-bit); the popup as write_scripted_popup writes it;
 *         whether its window is the one given, its answer, width, columns, least height,
 *         asked-for corner, origin and row height, whether its font is the popup font and
 *         whether the small font, and whether the window popups open over takes no input
 *         (16-bit each); how many calls on the system were made (one byte) and the calls */
extern int Popup_start(Popup *popup, void *unused, char *name, int sel, char *dflt,
                       GameWin *win, GRPort *port, RECT *rect, int kind);
extern void serve_named_texts(const char *texts);
extern void *g_restype_text_popup;
extern Font *g_popup_font_small;

#define START_TEXTS                                                                            \
    "POPTEXT\0@TITLE=A %STRING1 title\nFirst line\nSecond line\n@BUTTON=Go on\n\nApples\n"   \
    "Pears\nPlums\n\nunread\n\0"                                                               \
    "POPOPTS\0@WIDTH=240\n@HEIGHT 90\n@COLUMNS is 2\n@X=-12\n@Y=30\n@LENGTH=2\nPick one\n"  \
    "@OPTIONS\nOne\nTwo\nThree\n\0"                                                            \
    "POPCHECK\0@CHECKBOX\nChoose\n\nFirst\nSecond\nThird\n\0"                                  \
    "POPLIST\0@WIDTH=150\n@LISTBOX\n@LENGTH=1\n\nAlpha\nBeta\nGamma\nDelta\n\0"               \
    "POPEDIT\0@SMALLFONT\n@DEFAULT=Plymouth\nName it\n@PROMPT\nColony:\nSecond:\n\0"          \
    "POPCASE\0Before\n@prompt\nNever\n\0"                                                      \
    "POPDEFAULT\0@DEFAULT 3\n@TEXT\nWhich\n\nA\nB\nC\nD\n\0"                                   \
    "POPUNKNOWN\0Shown\n@UNKNOWN=1\nNot shown\n\0"                                             \
    "POPBUTTONS\0@TITLE\n@BUTTON=One\n@BUTTON=Two\n@BUTTON=Three\n@BUTTON=Four\nText\n\0"     \
    "POPEMPTY\0\0"                                                                             \
    "POPTEXTBACK\0@OPTIONS\nItem one\n@TEXT\nA line\n\nItem two\n\0"                           \
    "POPEDITS\0@DEFAULT=Unused\n@OPTIONS\nFirst:\nSecond:\nThird:\n\0"                         \
    "POPHIGH\0@WIDTH=\377"                                                                     \
    "77\n@YES 5\n@xray=6\n@Columns\nText\n\0"                                                  \
    "POPFORM\0Fill in\n@OPTIONS\nOne:\nTwo:\nThree:\nFour:\nFive:\n\0"                         \
    "POPNAME\0Name the colony\n@PROMPT\nName:\n\0"                                             \
    "COLONYFLAG\0The map shows a colony here.\n\0"                                             \
    "UNITFLAG\0The map shows units here.\n\0"                                                  \
    "TAXOPTIONS\0Pay the %NUMBER0 more\nDump %STRING3 at %NUMBER1%%\n\0"                           \
    "TEAPARTY\0%NUMBER0 %STRING0 thrown in at %STRING1 by %STRING2\n\0"                           \
    "TRADENONE\0No trade routes.\n\0"                                                           \
    "TRADENONE2\0No %STRING0 routes.\n\0"                                                       \
    "EXTINCT\0The %STRING0 are no more.\n\0"                                                    \
    "SAILPORT\0Sail to which port?\n\0"                                                         \
    "TRAVELPLACE\0Travel to which colony?\n\0"                                                  \
    "TRADESTART\0Select destination number %NUMBER0 for route\n\0"                              \
    "TRADEWHICH\0Sell which cargo?\n\0" \
    "BADCARGO\0No %STRING0, %STRING1 or %STRING2 wanted\n\0" \
    "BADHAGGLE0\0No more haggling over %STRING1\n\0" \
    "BADHAGGLE1\0No %STRING0 again\n\0" \
    "BADHAGGLE2\0No haggling at %NUMBER0\n\0" \
    "BADHAGGLE3\0No trade with you\n\0" \
    "TRADE0\0%STRING0 %STRING1 for %NUMBER0, at most %NUMBER1\n\0" \
    "TRADE1\0Then %NUMBER0 for %STRING1\n\0" \
    "BRING\0Bring %STRING0, %STRING1 and %STRING2\n\0" \
    "DEFICIT\0Nothing brought\n\0" \
    "BUYWHICH\0Buy %STRING0, %STRING1 or %STRING2?\n\0" \
    "BUY0\0%NUMBER2 %STRING0 by %STRING1 for %NUMBER0 of %NUMBER3, %NUMBER1 at least\n\0" \
    "BUY1\0Then %NUMBER0 for %STRING0\n\0" \
    "NOTENOUGH\0Only %NUMBER0 gold\n\0" \
    "FRIEND\0Ally zero\nAlly one\nAlly two\nAlly three\n\0" \
    "KINGBUY\0The crown buys %STRING0\n\0" \
    "LEARNSTAY\0Stay with the %STRING0 to learn %STRING1?\n@OPTIONS\nStay\nLeave\n\0" \
    "TEACHCONVERT\0A convert cannot learn\n\0" \
    "LEARNMAD\0The %STRING0 are angry\n\0" \
    "LEARNCRIMINAL\0No %STRING1 for a criminal\n\0" \
    "LEARNMASTER\0Already a %STRING1\n\0" \
    "LEARNALREADY\0The %STRING0 taught before\n\0" \
    "LEARNSLOW\0The %STRING0 are slow\n\0" \
    "LEARNLATER\0Later\n\0" \
    "LEARNDONE\0Now a %STRING1\n\0" \
    "INTERVENTION\0%STRING0 joins %STRING1, %STRING2, at %STRING3: %STRING4\n\0" \
    "COLONYOPTIONS\0@CHECKBOX\nReport on\n\nOne\nTwo\nThree\nFour\nFive\nSix\nSeven\nEight\nNine\nTen\n\0" \
    "GAMEOPTIONS\0@CHECKBOX\nPlay with\n\nNatives\nForeigners\nSlides\nEnd\nSaves\nCombat\nWater\nLessons\n\0" \
    "DEBUGOPTIONS\0@CHECKBOX\nShow\n\nA\nB\nC\nD\nE\nF\nG\n\0" \
    "SOUNDOPTIONS\0@CHECKBOX\nSound\n\nTunes\nEvents\nEffects\n\0" \
    "PICKMUSIC\0Play which?\n@OPTIONS\nA\nB\nC\nD\nE\nF\nG\nH\nI\nJ\nK\nL\nM\nN\n\0" \
    "PICKINDEPENDENCE\0@OPTIONS\nOne\nTwo\nThree\nFour\nFive\n\0" \
    "PICKMILITARY\0@OPTIONS\nOne\nTwo\nThree\nFour\n\0" \
    "PICKINDIAN\0@OPTIONS\nOne\nTwo\nThree\nFour\nFive\n\0" \
    "CASHTREASURE\0%NUMBER0 in treasure cashed\n\0" \
    "KINGGALLEON2\0The %STRING0 %STRING1 of %STRING2 carries it for %NUMBER0%%\n@OPTIONS\nNo\nYes\n\0" \
    "KINGGALLEON3\0Cortes: %STRING1, %STRING2, %NUMBER0%%\n@OPTIONS\nNo\nYes\n\0" \
    "LOOTCASH\0%NUMBER0 less %NUMBER1%% leaves %NUMBER2 at %STRING1 for the %STRING0\n\0" \
    "MEMORY\0Memory to spare\n\0" \
    "KINGRAISE\0Up %NUMBER0 to %NUMBER1%%\n\0" \
    "KINGLOWER\0Down %NUMBER0\nnow %NUMBER1%%\n\0" \
    "KINGNOTHING\0The tax stands\n\0" \
    "KINGWELCOME0\0At %STRING0, hail %STRING1\n\0" \
    "TEST\0%NUMBER0 units\n%NUMBER1 colonies\n\0" \
    "TRADEDELETE\0Delete which?\n\0" \
    "SUREDELETE\0Delete %STRING0?\n\nNo\nYes\n\0" \
    "EUROPENOTLEAVE\0No sailing home\n\0" \
    "OVERBOARD\0Throw what?\n\0" \
    "SEIZURE\0%STRING0 seized\n\0" \
    "SEIZURESEA\0%STRING0 taken at sea\n\0" \
    "SEIZURELAND\0%STRING0 taken ashore\n\0" \
    "CONTINENTAL\0%STRING0 joins the line\n\0" \
    "VETERAN\0%STRING0 hardened\n\0" \
    "VALOR\0%STRING0: %STRING1 to %STRING2\n\0" \
    "HAVETREATY\0%STRING0 near\n\0" \
    "KILLWAGONS\0%STRING0 burn the wagons\n\0" \
    "MADATWAGONS\0%STRING0 turn the wagons back\n\0" \
    "GRUDGEWAGONS\0%STRING0 trade, grudgingly\n\0" \
    "GREATLEADER2\0First of the leaders\nSecond\n\nFourth and last\n\0" \
    "TRADEWITH\0%NUMBER1 %STRING1 for %NUMBER0 %STRING0 or %NUMBER2 gold\n\nSwap\nSell\nLeave\n\0" \
    "TOOMANYUNITS\0No room for another unit\n\0" \
    "RAIDWREAK\0%STRING0 raid %STRING3 %STRING1\n\0" \
    "RAIDSTORES\0%STRING0 take %STRING2 from %STRING1\n\0" \
    "RAIDBURN\0%STRING0 burn the %STRING2 of %STRING1\n\0" \
    "RAIDSHIP\0%STRING0 sink a %STRING2 at %STRING1\n\0" \
    "RAIDGOLD\0%STRING0 take %NUMBER0 gold from %STRING1\n\0" \
    "RAIDNOTHING\0%STRING0 driven off from %STRING1\n\0" \
    "INDIANPEACE\0The %STRING0 make peace with the %STRING1\n\0" \
    "INDIANCOME\0%STRING0 people will come to trade\n\0" \
    "LANDHO\0Land ho! Name the new land\n@PROMPT\nName:\n\0" \
    "TUTORIAL2\0Now explore the land\n\0" \
    "SIGNTREATY\0The %STRING0 and the %STRING1 make peace\n\0" \
    "CANCELPEACE\0The %STRING0 end their peace with the %STRING1\n\0" \
    "DECLAREWAR\0The %STRING0 declare war on the %STRING1\n\0" \
    "CARGOUNLOAD\0Unload at %STRING0\n\0" \
    "CARGOLOAD\0Load at %STRING0\n\0" \
    "KEEPSTOCKADE\0The stockade must keep three\n\0" \
    "MORETHANTHREE\0No more than three at this work\n\0" \
    "FULL\0%STRING0 is full\n\0" \
    "ABANDON\0Leave %STRING0 empty?\n@OPTIONS\nStay\nLeave\n\0" \
    "ABANDON2\0Leave %STRING0, the last colony?\n@OPTIONS\nStay\nLeave\n\0" \
    "UNIV3\0The university is full\n\0" \
    "COLLEGE2\0The college is full\n\0" \
    "SCHOOL1\0The schoolhouse is full\n\0" \
    "NOTEACHER\0Nothing to teach\n\0" \
    "NEEDCOLLEGE\0A %STRING0 teaches in a college\n\0" \
    "NEEDUNIVERSITY\0A %STRING0 teaches in a university\n\0" \
    "NODOCKS\0No docks to fish from\n\0" \
    "SIEGE\0The colony is under siege\n\0" \
    "INDIANLAND\0The %STRING0 claim this land\n@OPTIONS\nTake it\nRespect the claim\nPay %NUMBER1 gold\n\0" \
    "INDIANBRIBE\0The %STRING0 take the gold\n\0" \
    "TUTORIAL7\0Build a stockade in %STRING0\n\0" \
    "TUTORIAL1\0The %STRING0 carries the first colonists\n\0" \
    "TUTORIAL11\0Explore with the %STRING0 of the %STRING1\n\0" \
    "TUTORIAL13\0Find a site for a colony\n\0" \
    "TUTORIAL14\0Soldiers guard the colonies\n\0" \
    "TUTORIAL15\0Put the people of %STRING0 to work\n\0" \
    "TUTORIAL3\0A good site, with %STRING0 near\n\0" \
    "TUTORIAL8\0The natives teach a %STRING0\n\0" \
    "TUTORIAL9\0Build a road here\n\0" \
    "TUTORIAL10\0Plough or clear this land\n\0" \
    "COUNTRIES\0Land one\nLand two\nLand three\nLand four\nLand five\nLand six\nLand seven\nLand eight\n\0" \
    "ORDINAL\0" "1st\n2nd\n3rd\n4th\n5th\n6th\n7th\n8th\n9th\n10th\n11th\n12th\n13th\n14th\n15th\n16th\n17th\n18th\n19th\n20th\n21st\n22nd\n23rd\n24th\n25th\n26th\n27th\n28th\n29th\n30th\n\0" \
    "KINGVICTORY\0%STRING1 beat %STRING2\nDown %NUMBER0 to %NUMBER1%%\n\0" \
    "KINGWIFE\0%STRING1 weds a %STRING2 time\nUp %NUMBER0 to %NUMBER1%%\n\0" \
    "KINGWAR\0War with %STRING2\nUp %NUMBER0 to %NUMBER1%%\n\0" \
    "KINGNAVACT\0A naval act, %STRING0\nUp %NUMBER0\n\0" \
    "KINGSTAMPACT\0Stamps for %STRING2\nUp %NUMBER0 to %NUMBER1%%\n\0" \
    "KINGNEWWAR\0%STRING0 %STRING1: war on the %STRING2\nTake %NUMBER0 and %NUMBER1 soldiers\n\0" \
    "DOS\0Leave for the system?\n@OPTIONS\nKeep playing\nSave first\nLeave\n\0" \
    "TUTORIAL16\0Grow more food\n\0" \
    "KISSUP\0%STRING1 boycotts %STRING0\nPay %NUMBER0?\n@OPTIONS\nNo\nNot now\nPay\n\0" \
    "KISSSORRY\0Only %NUMBER0 in the treasury\n\0" \
    "\0"
static const char *const start_text_names[] = {
    "POPTEXT", "POPOPTS", "POPCHECK", "POPLIST", "POPEDIT", "POPCASE", "POPDEFAULT",
    "POPUNKNOWN", "POPBUTTONS", "POPEMPTY", "POPTEXTBACK", "POPEDITS", "POPHIGH", "POPFORM",
    "POPNAME", "NOSUCH",
};
static const char *const typed_texts[] = { "", "Jamestown", "Far too long for the box given" };

#define CLASS_DIGIT_FOR_POPUPS 2
#define NAME_SLOT_COUNT_FOR_POPUPS 7

struct popup_start_case {
    i16 text;
    i16 chosen;
    i16 typed;
    i16 given_window;
    i16 given_area;
    RECT area;
    i16 kind;
    i16 font_handle;
    i16 font_height;
    i16 small_font_handle;
    i16 small_font_height;
} __attribute__((packed));

static void fill_the_name_slots(void)
{
    int slot;

    for (slot = 0; slot < NAME_SLOT_COUNT_FOR_POPUPS; slot++) {
        __builtin_memset(g_name_slots[slot], 0, sizeof g_name_slots[slot]);
        __builtin_memcpy(g_name_slots[slot], "Slot ", 5);
        g_name_slots[slot][5] = (char)('0' + slot);
    }
}

/* Starts the popup as the case asks, through the routine being checked. */
typedef int (*popup_starter)(const struct popup_start_case *starting, char *name, char *typed,
                             GameWin *window, RECT *area);

static int start_popup_fully(const struct popup_start_case *starting, char *name, char *typed,
                             GameWin *window, RECT *area)
{
    return Popup_start(&popup, 0, name, starting->chosen, typed, window, 0, area,
                       starting->kind);
}

static void run_popup_start_cases(popup_starter start)
{
    struct popup_script script;
    struct popup_start_case starting;
    Font small_font;
    RECT area;
    GameWin *window;
    char name[0x20];
    char typed[0x50];
    int step;
    int digit;
    int started;

    for (digit = '0'; digit <= '9'; digit++)
        _ctype[digit + 1] |= CLASS_DIGIT_FOR_POPUPS;
    __builtin_memcpy(&g_restype_text_popup, "TEXT", sizeof g_restype_text_popup);
    serve_named_texts(START_TEXTS);
    while (read_popup_script(&script) && read_exactly(&starting, sizeof starting)) {
        for (step = 0; step < SCRIPT_STEPS; step++)
            run_popup_step(&script.steps[step]);
        fill_the_name_slots();
        __builtin_memset(&g_main_win, 0, sizeof g_main_win);
        ((Screen *)&g_main_win)->win = (void *)MADE_CONTROLS_OWNER;
        g_popup_owner = (EventWin *)&g_main_win;
        font.hfont = starting.font_handle;
        font.height = starting.font_height;
        g_popup_font = &font;
        small_font.hfont = starting.small_font_handle;
        small_font.height = starting.small_font_height;
        g_popup_font_small = &small_font;
        __builtin_strcpy(name, start_text_names[starting.text]);
        if (starting.typed >= 0)
            __builtin_strcpy(typed, typed_texts[starting.typed]);
        window = starting.given_window ? GIVEN_POPUP_WINDOW : 0;
        area = starting.area;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        started = start(&starting, name, starting.typed >= 0 ? typed : 0, window,
                        starting.given_area ? &area : 0);
        write_i16(started);
        write_scripted_popup();
        write_i16(popup.win == window);
        write_i16(popup.result);
        write_i16(popup.width);
        write_i16(popup.cols);
        write_i16(popup.min_height);
        write_i16(popup.req_x);
        write_i16(popup.req_y);
        write_i16(popup.org_x);
        write_i16(popup.org_y);
        write_i16(popup.row_h);
        write_i16(popup.font == &font);
        write_i16(popup.font == &small_font);
        write_i16(((Screen *)&g_main_win)->disabled);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
        width_of_a_letter = 0;
    }
    serve_named_texts(0);
    g_popup_font_small = 0;
}

static void run_Popup_start_cases(void) { run_popup_start_cases(start_popup_fully); }

/* text_dialog_plain_1008_db4e and its six copies
 * case:   as for Popup_start, whose text to type, window and area are not used
 * answer: as for Popup_start */
#define TEXT_DIALOG_PLAIN_RUNNER(routine)                                                       \
    extern int routine(void *popup, void *dialog_ctx, void *name, int sel, int kind);          \
    static int start_popup_through_##routine(const struct popup_start_case *starting,          \
                                             char *name, char *typed, GameWin *window,         \
                                             RECT *area)                                       \
    {                                                                                          \
        (void)typed;                                                                           \
        (void)window;                                                                          \
        (void)area;                                                                            \
        return routine(&popup, 0, name, starting->chosen, starting->kind);                     \
    }                                                                                          \
    static void run_##routine##_cases(void)                                                    \
    {                                                                                          \
        run_popup_start_cases(start_popup_through_##routine);                                  \
    }
TEXT_DIALOG_PLAIN_RUNNER(text_dialog_plain_1008_db4e)
TEXT_DIALOG_PLAIN_RUNNER(text_dialog_plain_1010_ef3c)
TEXT_DIALOG_PLAIN_RUNNER(text_dialog_plain_1018_b4bd)
TEXT_DIALOG_PLAIN_RUNNER(text_dialog_plain_1020_ad27)
TEXT_DIALOG_PLAIN_RUNNER(text_dialog_plain_1028_e509)
TEXT_DIALOG_PLAIN_RUNNER(text_dialog_plain_1030_ef1a)
TEXT_DIALOG_PLAIN_RUNNER(text_dialog_plain_1048_e7f3)

/* popup_ask, popup_ask_nocancel, popup_ask_number and run_text_dialog
 * The texts of START_TEXTS are served by name, as for Popup_start. The popup is sized and
 * drawn as for Popup_exec, with the report window showing none. Each time it is run, the
 * modal wait ends after the case's modal tasks, and at its answering task a handler gives
 * the popup the round's answer, changes the check boxes asked and numbers its controls'
 * windows.
 * case:   which of start_text_names is asked for, the letters a box takes (the number asked
 *         for, the item chosen) and which of typed_texts is given, -1 for none; which of
 *         first_names the first name slot starts with, the others holding "Slot 1" to
 *         "Slot 6"; how many copies of a box's text the system
 *         gives empty before "Typed in"; the modal and answering tasks of each round; the
 *         answers of the first, the second and every later round; the popup's figure and
 *         nation; the popup font's and the small font's handle and height; the first call
 *         noted (16-bit each); what the system answers (32-bit); the width of a letter
 *         (16-bit); the popup text, highlight, third and fourth colours (one byte each);
 *         the desktop's edges; the popup's flags, the check marks and the check boxes
 *         changed when it is answered (16-bit each); the system's first tick count (32-bit)
 *         and how far each reading moves it on (16-bit)
 * answer: what the routine gives; the popup's figure, tribe and nation afterwards; whether
 *         the window popups open over takes no input and whether a popup is current
 *         (16-bit each); the first two numbers of the messages (32-bit each); the check marks, the
 *         extra button kept and whether help was offered (16-bit each); the tick count the
 *         system would give next (32-bit); the name slots; how
 *         many calls were noted (one byte) and the calls, each task noted with the game's
 *         modal window. */
#define ASKING_ROUNDS_TOLD_APART 3
/* The handle heap.c's stand-in for MSAllocateHandle gives, for the popup's block. */
#define ASKED_POPUP_HEAP_HANDLE 5
#define ASKED_POPUP_BYTES 0x800
#define NO_FRAME (-1)
/* What the globals the routines may write hold before each case. */
#define FIRST_NUMBER_BEFORE 0x12345L
#define SECOND_NUMBER_BEFORE 0x6789L
#define EXTRA_BUTTON_BEFORE 0x77
#define HELP_OFFERED_BEFORE 0x55

static const char *const first_names[] = {"Slot 0", "", "417", "-12"};

struct ask_case {
    i16 text;
    i16 letter_limit;
    i16 typed;
    i16 first_name;
    i16 empty_texts;
    i16 modal_tasks;
    i16 answering_task;
    i16 answers[ASKING_ROUNDS_TOLD_APART];
    i16 figure;
    i16 nation;
    i16 font_handle;
    i16 font_height;
    i16 small_font_handle;
    i16 small_font_height;
    i16 first_call;
    far_ref system_answer;
    i16 letter_width;
    unsigned char colours[4];
    i16 desktop[4];
    i16 kind;
    i16 check_marks;
    i16 flipped_checks;
    i32 ticks;
    i16 tick_step;
} __attribute__((packed));

static struct ask_case ask_given;
static int asking_round;
static int asking_round_started_at;
static char asked_popup_block[ASKED_POPUP_BYTES];

static void number_controls_of(Popup *asked)
{
    DlgControl *control;
    int window = FIRST_NUMBERED_CONTROL_WINDOW;

    for (control = ((DialogWin *)((char *)asked->win + PORT_DIALOG_BASE))->first_ctl;
         control != 0; control = control->next)
        control->hwnd = window++;
}

static void answer_the_asked_popup(struct noted_call *note)
{
    Popup *asked = g_cur_dialog;
    int task_of_the_round;
    int answering_round;
    int check;

    note->long_number = modal_window_mark();
    tasks_handled++;
    task_of_the_round = tasks_handled - asking_round_started_at;
    if (task_of_the_round == ask_given.modal_tasks) {
        EventWin_EndModal((EventWin *)((char *)asked->win + PORT_DIALOG_BASE));
        g_modal_done = 1;
    }
    if (task_of_the_round != ask_given.answering_task)
        return;
    answering_round = asking_round < ASKING_ROUNDS_TOLD_APART - 1
                          ? asking_round
                          : ASKING_ROUNDS_TOLD_APART - 1;
    asked->result = ask_given.answers[answering_round];
    asked->flags |= POPUP_ANSWERED;
    for (check = 0; check < asked->n_items; check++)
        if (ask_given.flipped_checks & (1 << check))
            asked->checks[check].checked = !asked->checks[check].checked;
    number_controls_of(asked);
    asking_round++;
    asking_round_started_at = tasks_handled;
}

static void run_popup_ask_cases(int (*ask)(void *name, int number, void *typed, int kind))
{
    Font small_font;
    char name[0x20];
    char typed[0x50];
    int digit;
    int answer;

    for (digit = '0'; digit <= '9'; digit++)
        _ctype[digit + 1] |= CLASS_DIGIT_FOR_POPUPS;
    __builtin_memcpy(&g_restype_text_popup, "TEXT", sizeof g_restype_text_popup);
    start_drawing_popups();
    serve_named_texts(START_TEXTS);
    do_task_listener = answer_the_asked_popup;
    asking_a_stack_popup = 1;
    while (read_exactly(&ask_given, sizeof ask_given)) {
        __builtin_memset(&popup, 0, sizeof popup);
        __builtin_memset(&given, 0, sizeof given);
        given.system_answer = ask_given.system_answer;
        __builtin_memcpy(given.desktop, ask_given.desktop, sizeof given.desktop);
        width_of_a_letter = ask_given.letter_width;
        set_the_popup_tables();
        memory_by_handle[ASKED_POPUP_HEAP_HANDLE] = asked_popup_block;
        keep_radio_items_in_memory((int)(given.system_answer % MEMORY_HANDLE_COUNT));
        init_button_listener = note_button_made;
        __builtin_memset(&g_main_win, 0, sizeof g_main_win);
        ((Screen *)&g_main_win)->win = (void *)MADE_CONTROLS_OWNER;
        g_backdrop_win = 0;
        g_popup_owner = (EventWin *)&g_main_win;
        g_cur_dialog = 0;
        __builtin_memset(&g_report_window, 0, sizeof g_report_window);
        g_report_window.kind = -1;
        dialog_part_of(&g_report_window)->win = (void *)MAIN_REPORT_WINDOW;
        g_popup_dude = ask_given.figure;
        g_popup_tribe = NO_FRAME;
        g_popup_nation = ask_given.nation;
        font.hfont = ask_given.font_handle;
        font.height = ask_given.font_height;
        g_popup_font = &font;
        small_font.hfont = ask_given.small_font_handle;
        small_font.height = ask_given.small_font_height;
        g_popup_font_small = &small_font;
        g_popup_text_color = ask_given.colours[0];
        g_popup_hilite_color = ask_given.colours[1];
        g_popup_m2 = ask_given.colours[2];
        g_popup_m3 = ask_given.colours[3];
        fill_the_name_slots();
        __builtin_strcpy(g_name_slots[0], first_names[ask_given.first_name]);
        g_text_args[0] = FIRST_NUMBER_BEFORE;
        g_text_args[1] = SECOND_NUMBER_BEFORE;
        g_check_mask = ask_given.check_marks;
        g_chosen_item = EXTRA_BUTTON_BEFORE;
        g_dialog_help_used = HELP_OFFERED_BEFORE;
        ticks_to_report = ask_given.ticks;
        ticks_step = ask_given.tick_step;
        __builtin_strcpy(name, start_text_names[ask_given.text]);
        if (ask_given.typed >= 0)
            __builtin_strcpy(typed, typed_texts[ask_given.typed]);
        empty_window_texts = ask_given.empty_texts;
        asked_dialog_part = 0;
        asking_round = 0;
        asking_round_started_at = 0;
        tasks_handled = 0;
        g_modal_done = 0;
        unlocks_asked = 0;
        heap_block_unlocks_asked = 0;
        note_from(ask_given.first_call);
        answer = ask(name, ask_given.letter_limit, ask_given.typed >= 0 ? typed : 0, ask_given.kind);
        noting_a_stretch = 0;
        write_i16(answer);
        write_i16(g_popup_dude);
        write_i16(g_popup_tribe);
        write_i16(g_popup_nation);
        write_i16(((Screen *)&g_main_win)->disabled);
        write_i16(g_cur_dialog != 0);
        write_exactly(g_text_args, 2 * sizeof(int32_t));
        write_i16(g_check_mask);
        write_i16(g_chosen_item);
        write_i16(g_dialog_help_used);
        write_exactly(&ticks_to_report, sizeof(int32_t));
        write_exactly(g_name_slots, EXEC_NAME_SLOT_BYTES);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
        init_button_listener = 0;
        memory_by_handle[given.system_answer % MEMORY_HANDLE_COUNT] = 0;
        memory_by_handle[ASKED_POPUP_HEAP_HANDLE] = 0;
        empty_window_texts = 0;
        width_of_a_letter = 0;
    }
    asked_dialog_part = 0;
    asking_a_stack_popup = 0;
    do_task_listener = 0;
    ticks_step = 0;
    serve_named_texts(0);
    g_popup_font_small = 0;
    stop_drawing_popups();
}

extern int popup_ask(void *ctx, void *name, int max_len, void *dflt);

static int ask_with_a_cancel(void *name, int letter_limit, void *typed, int kind)
{
    (void)kind;
    return popup_ask(0, name, letter_limit, typed);
}

static int ask_without_a_cancel(void *name, int letter_limit, void *typed, int kind)
{
    (void)kind;
    return popup_ask_nocancel(0, name, letter_limit, typed);
}

static int ask_for_a_number(void *name, int number, void *typed, int kind)
{
    (void)typed;
    (void)kind;
    return popup_ask_number(0, name, number);
}

static int run_a_text_dialog(void *name, int chosen, void *typed, int kind)
{
    (void)typed;
    return run_text_dialog(0, name, chosen, 0, 0, 0, kind);
}

static void run_popup_ask_cases_through_popup_ask(void) { run_popup_ask_cases(ask_with_a_cancel); }
static void run_popup_ask_nocancel_cases(void) { run_popup_ask_cases(ask_without_a_cancel); }
static void run_popup_ask_number_cases(void) { run_popup_ask_cases(ask_for_a_number); }
static void run_run_text_dialog_cases(void) { run_popup_ask_cases(run_a_text_dialog); }

/* The small functions each module of the original has to show a popup from a text: those
 * that run it once through run_text_dialog are run as popup_ask's runner runs it, those that
 * start it as Popup_start's runner starts it. */
#define DIALOG_RUNNER(routine, call)                                                            \
    static int run_dialog_through_##routine(void *name, int chosen, void *typed, int kind)     \
    {                                                                                          \
        (void)name;                                                                            \
        (void)chosen;                                                                          \
        (void)typed;                                                                           \
        (void)kind;                                                                            \
        return call;                                                                           \
    }                                                                                          \
    static void run_##routine##_cases(void) { run_popup_ask_cases(run_dialog_through_##routine); }

#define STARTING_RUNNER(routine, call)                                                          \
    static int start_popup_through_##routine(const struct popup_start_case *starting,          \
                                             char *name, char *typed, GameWin *window,         \
                                             RECT *area)                                       \
    {                                                                                          \
        (void)starting;                                                                        \
        (void)typed;                                                                           \
        (void)window;                                                                          \
        (void)area;                                                                            \
        return call;                                                                           \
    }                                                                                          \
    static void run_##routine##_cases(void) { run_popup_start_cases(start_popup_through_##routine); }

DIALOG_RUNNER(text_dialog_1008_ebd0, text_dialog_1008_ebd0(0, name, chosen, kind))
DIALOG_RUNNER(text_dialog_1010_f161, text_dialog_1010_f161(0, name, chosen, kind))
DIALOG_RUNNER(text_dialog_1018_b525, text_dialog_1018_b525(0, name, chosen, kind))
DIALOG_RUNNER(text_dialog_1020_b169, text_dialog_1020_b169(0, name, chosen, kind))
DIALOG_RUNNER(text_dialog_1020_e7b1, text_dialog_1020_e7b1(0, name, chosen, kind))
DIALOG_RUNNER(text_dialog_1028_e598, text_dialog_1028_e598(0, name, chosen, kind))
DIALOG_RUNNER(text_dialog_1030_f2a8, text_dialog_1030_f2a8(0, name, chosen, kind))
DIALOG_RUNNER(text_dialog_1038_8c3c, text_dialog_1038_8c3c(0, name, chosen, kind))
DIALOG_RUNNER(text_dialog_1048_ecef, text_dialog_1048_ecef(0, name, chosen, kind))
DIALOG_RUNNER(text_dialog_1050_8e85, text_dialog_1050_8e85(0, name, chosen, kind))
DIALOG_RUNNER(text_dialog_1008_e651, text_dialog_1008_e651(0, name, kind))
DIALOG_RUNNER(text_dialog_1010_f0c1, text_dialog_1010_f0c1(0, name, kind))
DIALOG_RUNNER(text_dialog_1018_b4fb, text_dialog_1018_b4fb(0, name, kind))
DIALOG_RUNNER(text_dialog_1020_b05e, text_dialog_1020_b05e(0, name, kind))
DIALOG_RUNNER(text_dialog_1020_e787, text_dialog_1020_e787(0, name, kind))
DIALOG_RUNNER(text_dialog_1028_e56e, text_dialog_1028_e56e(0, name, kind))
DIALOG_RUNNER(text_dialog_1030_f158, text_dialog_1030_f158(0, name, kind))
DIALOG_RUNNER(text_dialog_1038_8b3c, text_dialog_1038_8b3c(0, name, kind))
DIALOG_RUNNER(text_dialog_1048_e911, text_dialog_1048_e911(0, name, kind))
DIALOG_RUNNER(show_text_dialog_1048_e3ae, show_text_dialog_1048_e3ae(name, kind))
DIALOG_RUNNER(show_text_dialog_a, show_text_dialog_a(name, kind))
DIALOG_RUNNER(text_dialog_1008_db8c, text_dialog_1008_db8c(0, name))
DIALOG_RUNNER(text_dialog_1010_ed45, text_dialog_1010_ed45(0, name))
DIALOG_RUNNER(text_dialog_1018_b496, text_dialog_1018_b496(0, name))
DIALOG_RUNNER(text_dialog_1020_ad65, text_dialog_1020_ad65(0, name))
DIALOG_RUNNER(text_dialog_1020_e760, text_dialog_1020_e760(0, name))
DIALOG_RUNNER(text_dialog_1028_e547, text_dialog_1028_e547(0, name))
DIALOG_RUNNER(text_dialog_1030_ef58, text_dialog_1030_ef58(0, name))
DIALOG_RUNNER(text_dialog_1038_8940, text_dialog_1038_8940(0, name))
DIALOG_RUNNER(text_dialog_1048_e6ed, text_dialog_1048_e6ed(0, name))
DIALOG_RUNNER(show_text_dialog_1008_cdf3, show_text_dialog_1008_cdf3(name))
DIALOG_RUNNER(show_text_dialog_1010_e528, show_text_dialog_1010_e528(name))
DIALOG_RUNNER(show_text_dialog_1018_b3d1, show_text_dialog_1018_b3d1(name))
DIALOG_RUNNER(show_text_dialog_1020_aa02, show_text_dialog_1020_aa02(name))
DIALOG_RUNNER(show_text_dialog_1020_e73b, show_text_dialog_1020_e73b(name))
DIALOG_RUNNER(show_text_dialog_1028_e48e, show_text_dialog_1028_e48e(name))
DIALOG_RUNNER(show_text_dialog_1030_ec0a, show_text_dialog_1030_ec0a(name))
DIALOG_RUNNER(show_text_dialog_1038_865b, show_text_dialog_1038_865b(name))
STARTING_RUNNER(show_plain_dialog_1008_cd53, show_plain_dialog_1008_cd53(&popup, name, starting->kind))
STARTING_RUNNER(show_plain_dialog_1010_ec06, show_plain_dialog_1010_ec06(&popup, name, starting->kind))
STARTING_RUNNER(show_plain_dialog_1018_b41f, show_plain_dialog_1018_b41f(&popup, name, starting->kind))
STARTING_RUNNER(show_plain_dialog_1020_a8d3, show_plain_dialog_1020_a8d3(&popup, name, starting->kind))
STARTING_RUNNER(show_plain_dialog_1028_e43b, show_plain_dialog_1028_e43b(&popup, name, starting->kind))
STARTING_RUNNER(show_plain_dialog_1030_ebb7, show_plain_dialog_1030_ebb7(&popup, name, starting->kind))
STARTING_RUNNER(show_plain_dialog_1048_dde3, show_plain_dialog_1048_dde3(&popup, name, starting->kind))
STARTING_RUNNER(text_plain_step_1010_ed15, text_plain_step_1010_ed15(&popup, 0, name, starting->kind))
STARTING_RUNNER(text_plain_step_1048_de5f, text_plain_step_1048_de5f(&popup, 0, name, starting->kind))
STARTING_RUNNER(show_plain_step_1010_e484, show_plain_step_1010_e484(&popup, 0, name))
STARTING_RUNNER(show_plain_step_1048_e8e4, show_plain_step_1048_e8e4(&popup, 0, name))
STARTING_RUNNER(show_text_dialog_1048_e35c, show_text_dialog_1048_e35c(&popup, name))

/* win_draw_text_default starts the popup with its own flags, which its runner sets to the
 * case's kind less the flag of a popup drawn, which would close a window the case does not
 * have. It gives nothing, so its runner answers 0. */
#define POPUP_DRAWN_FLAG 0x20
STARTING_RUNNER(win_draw_text_default,
                (popup.flags = starting->kind & ~POPUP_DRAWN_FLAG,
                 win_draw_text_default(&popup, name, starting->chosen, 0), 0))
/* Those that frame the popup are given the frame as the case's flags. */
DIALOG_RUNNER(game_text_dialog, game_text_dialog((char *)name, chosen))
DIALOG_RUNNER(text_dialog_sel_b0, text_dialog_sel_b0(name, kind))
DIALOG_RUNNER(text_dialog_dude, text_dialog_dude(name, chosen, kind))
DIALOG_RUNNER(text_dialog_nation, text_dialog_nation(name, chosen, kind))
DIALOG_RUNNER(text_dialog_tribe, text_dialog_tribe(name, chosen, kind))
/* The shared stand-ins define popm for the routines that show their messages through it, so
 * the original is built under another name (window_system.renamed_routines). */
extern int original_popm(void *msg, int value);
DIALOG_RUNNER(popm, original_popm(name, kind))
DIALOG_RUNNER(popi, popi(name, kind))
DIALOG_RUNNER(popk, popk(name))
DIALOG_RUNNER(ask_text_resource, ask_text_resource((char *)name))
/* memory_check shows a text of its own, and the case's is not read. */
DIALOG_RUNNER(memory_check, (memory_check(), 0))

/* test_routine
 * Run as popup_ask's runner runs its routines, the case's text, letters and flags unused.
 * case:   the game's flags, how many units and how many colonies the game counts (16-bit
 *         each).
 * answer: before popup_ask's answer, the game's flags (16-bit). */
extern void test_routine(void);

struct cheat_test_case {
    i16 game_flags;
    i16 unit_count;
    i16 colony_count;
} __attribute__((packed));

static int war_tested(void *name, int chosen, void *typed, int kind)
{
    struct cheat_test_case test;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&test, sizeof test))
        exit(1);
    g_game.game_flags = test.game_flags;
    g_game.unit_count = test.unit_count;
    g_game.colony_count = test.colony_count;
    test_routine();
    write_i16(g_game.game_flags);
    return 0;
}

static void run_test_routine_cases(void) { run_popup_ask_cases(war_tested); }

/* find_colony and top_unit_in_square
 * Run as popup_ask's runner runs its routines, the square searched given as the case's
 * letters (its column) and flags (its row). The case goes on with the square's own case:
 * case:   the map's width and height (16-bit each); the feature and continent bytes every
 *         square of the map holds (one byte each); how many records the game counts
 *         (16-bit); for each of SEARCHED_RECORDS records, its column and row (one byte each)
 *         and the record it lies under (16-bit), which a colony's record does not have.
 * The text pool holds SEARCH_POOL's texts, the first the adjective of every nation. */
#define SEARCHED_RECORDS 4
#define SEARCH_PLANE_BYTES 4176
#define SEARCH_FEATURE_PLANE 1
#define SEARCH_CONTINENT_PLANE 2
#define SEARCH_POOL "Dutch\0French\0"
#define SEARCH_POOL_TEXT_COUNT 2
#define SEARCH_BEYOND_COUNT_TEXT "none"

__attribute__((weak)) MapSize g_map_size;

struct searched_record {
    unsigned char x;
    unsigned char y;
    i16 under;
} __attribute__((packed));

struct square_search_case {
    i16 width;
    i16 height;
    unsigned char features;
    unsigned char continent;
    i16 record_count;
    struct searched_record records[SEARCHED_RECORDS];
} __attribute__((packed));

static struct square_search_case search_given;
static unsigned char search_planes[4][SEARCH_PLANE_BYTES];
static char search_pool[sizeof SEARCH_POOL];

static void serve_the_search_pool(void)
{
    __builtin_memcpy(search_pool, SEARCH_POOL, sizeof search_pool);
    g_text_pool.ptr = search_pool;
    g_text_count = SEARCH_POOL_TEXT_COUNT;
    __builtin_strcpy(g_str_null, SEARCH_BEYOND_COUNT_TEXT);
}

static void set_up_the_square_searched(void)
{
    if (!read_exactly(&search_given, sizeof search_given))
        exit(1);
    __builtin_memset(search_planes, 0, sizeof search_planes);
    __builtin_memset(search_planes[SEARCH_FEATURE_PLANE], search_given.features,
                     SEARCH_PLANE_BYTES);
    __builtin_memset(search_planes[SEARCH_CONTINENT_PLANE], search_given.continent,
                     SEARCH_PLANE_BYTES);
    g_plane0 = search_planes[0];
    g_plane1 = search_planes[1];
    g_plane2 = search_planes[2];
    g_plane3 = search_planes[3];
    g_map_size.w = search_given.width;
    g_map_size.h = search_given.height;
    serve_the_search_pool();
}

static int search_for_a_colony(void *name, int x, void *typed, int y)
{
    int record;

    (void)name;
    (void)typed;
    set_up_the_square_searched();
    __builtin_memset(g_colonies, 0, SEARCHED_RECORDS * sizeof g_colonies[0]);
    g_game.colony_count = search_given.record_count;
    for (record = 0; record < SEARCHED_RECORDS; record++) {
        g_colonies[record].x = search_given.records[record].x;
        g_colonies[record].y = search_given.records[record].y;
    }
    return find_colony(x, y);
}

static int search_for_a_unit(void *name, int x, void *typed, int y)
{
    int record;

    (void)name;
    (void)typed;
    set_up_the_square_searched();
    __builtin_memset(g_units, 0, SEARCHED_RECORDS * sizeof g_units[0]);
    g_game.unit_count = search_given.record_count;
    for (record = 0; record < SEARCHED_RECORDS; record++) {
        g_units[record].x = search_given.records[record].x;
        g_units[record].y = search_given.records[record].y;
        g_units[record].link = search_given.records[record].under;
    }
    return top_unit_in_square(x, y);
}

static void run_find_colony_cases(void) { run_popup_ask_cases(search_for_a_colony); }
static void run_top_unit_in_square_cases(void) { run_popup_ask_cases(search_for_a_unit); }

/* say_where
 * Run as find_colony's runner runs it, the square given as the case's letters (its column)
 * and flags (its row). The square's case goes on with the asker's own case:
 * case:   the nation asking (16-bit); whether sea lanes are named (16-bit); the terrain
 *         byte every square of the map holds (one byte). The colonies are those of the
 *         square's case, each named COLONY_NAME and its letter; the nations' names are
 *         the pool's texts in turn, and the high seas a text past the pool.
 * answer: before popup_ask's answer, the line, which starts as SAID_LINE_START, and the
 *         colony last asked for (16-bit), which starts at COLONY_ASKED_BEFORE. */
#define SAID_LINE_BYTES 0x40
#define SAID_LINE_START "Near "
#define COLONY_NAME "Colony "
#define COLONY_ASKED_BEFORE 0x55
#define MISC_HIGH_SEAS_WORD 60
#define HIGH_SEAS_TEXT 2

struct say_where_case {
    i16 nation;
    i16 names_sea_lanes;
    unsigned char terrain;
} __attribute__((packed));

static int say_where_asked(void *name, int x, void *typed, int y)
{
    struct say_where_case where;
    char line[SAID_LINE_BYTES];
    int record;
    int nation;

    (void)name;
    (void)typed;
    set_up_the_square_searched();
    if (!read_exactly(&where, sizeof where))
        exit(1);
    __builtin_memset(g_colonies, 0, SEARCHED_RECORDS * sizeof g_colonies[0]);
    g_game.colony_count = search_given.record_count;
    for (record = 0; record < SEARCHED_RECORDS; record++) {
        g_colonies[record].x = search_given.records[record].x;
        g_colonies[record].y = search_given.records[record].y;
        __builtin_strcpy(g_colonies[record].name, COLONY_NAME);
        g_colonies[record].name[sizeof COLONY_NAME - 1] = (char)('A' + record);
    }
    __builtin_memset(search_planes[0], where.terrain, SEARCH_PLANE_BYTES);
    for (nation = 0; nation < 4; nation++) {
        g_nation_name_word[nation] = nation % SEARCH_POOL_TEXT_COUNT;
        g_nation_name[nation] = (nation + 1) % SEARCH_POOL_TEXT_COUNT;
    }
    g_misc_words[MISC_HIGH_SEAS_WORD] = HIGH_SEAS_TEXT;
    __builtin_memset(line, 0, sizeof line);
    __builtin_strcpy(line, SAID_LINE_START);
    g_cur_colony_idx = COLONY_ASKED_BEFORE;
    say_where(line, x, y, where.nation, where.names_sea_lanes);
    write_exactly(line, sizeof line);
    write_i16(g_cur_colony_idx);
    return 0;
}

static void run_say_where_cases(void) { run_popup_ask_cases(say_where_asked); }

/* tribe_burn_missions
 * Run as popup_ask's runner runs its routines, the tribe given as the case's letters and
 * the European power as its flags. The case goes on with the missions' own case:
 * case:   the control byte of each European power (one byte each); how many settlements
 *         the game counts (16-bit); for each of BURNED_SETTLEMENTS settlements, its owner
 *         and mission bytes (one byte each). The text pool holds SEARCH_POOL's texts; every
 *         tribe's name is the second and its adjective the first, and each power's home port
 *         and adjective are the two, its adjective the first for an even power.
 * answer: before popup_ask's answer, the settlements' mission bytes. */
#define BURNED_SETTLEMENTS 4
#define TRIBES_NAMED 8
#define NAME_WORD 1
#define ADJECTIVE_WORD 0
#define POWER_ADJECTIVE_WORD(nation) ((nation) % 2)
#define POWER_NAME_WORD(nation) (1 - POWER_ADJECTIVE_WORD(nation))

struct burned_settlement {
    unsigned char owner;
    unsigned char mission;
} __attribute__((packed));

struct burn_case {
    unsigned char controls[4];
    i16 settlement_count;
    struct burned_settlement settlements[BURNED_SETTLEMENTS];
} __attribute__((packed));

static void read_and_set_up_the_burn(void)
{
    struct burn_case burn;
    int index;

    if (!read_exactly(&burn, sizeof burn))
        exit(1);
    serve_the_search_pool();
    for (index = 0; index < TRIBES_NAMED; index++) {
        g_tribe[index].name = NAME_WORD;
        g_tribe[index].adjective = ADJECTIVE_WORD;
    }
    for (index = 0; index < 4; index++) {
        g_nation_name_word[index] = POWER_NAME_WORD(index);
        g_nation_adjective[index] = POWER_ADJECTIVE_WORD(index);
        g_nation_text[index].control = burn.controls[index];
    }
    __builtin_memset(g_settlements, 0, BURNED_SETTLEMENTS * sizeof g_settlements[0]);
    g_game.settlement_count = burn.settlement_count;
    for (index = 0; index < BURNED_SETTLEMENTS; index++) {
        g_settlements[index].owner = burn.settlements[index].owner;
        g_settlements[index].mission = burn.settlements[index].mission;
    }
}

static void write_the_missions(void)
{
    int index;

    for (index = 0; index < BURNED_SETTLEMENTS; index++)
        write_exactly(&g_settlements[index].mission, 1);
}

static int burn_missions_asked(void *name, int tribe, void *typed, int nation)
{
    (void)name;
    (void)typed;
    read_and_set_up_the_burn();
    tribe_burn_missions(tribe, nation);
    write_the_missions();
    return 0;
}

static void run_tribe_burn_missions_cases(void) { run_popup_ask_cases(burn_missions_asked); }

/* mission_burned
 * Run as tribe_burn_missions's runner runs it, the text shown given as the case's text, or
 * none by the runner without a text. The missions' case goes on with the treaty the
 * burning tribe holds with the power and the one the power holds with it (one byte each).
 * answer: before popup_ask's answer, the settlements' mission bytes and the two treaties
 *         (one byte each). */
extern void mission_burned(void *text, int tribe, int nation);

struct mission_case {
    unsigned char tribes_treaty;
    unsigned char powers_treaty;
} __attribute__((packed));

static void burn_a_mission(void *text, int tribe, int nation)
{
    struct mission_case mission;
    unsigned char treaty;

    read_and_set_up_the_burn();
    if (!read_exactly(&mission, sizeof mission))
        exit(1);
    set_treaty(tribe + 4, nation, mission.tribes_treaty);
    set_treaty(nation, tribe + 4, mission.powers_treaty);
    mission_burned(text, tribe, nation);
    write_the_missions();
    treaty = (unsigned char)get_treaty(tribe + 4, nation);
    write_exactly(&treaty, 1);
    treaty = (unsigned char)get_treaty(nation, tribe + 4);
    write_exactly(&treaty, 1);
}

static int mission_burned_with_a_text(void *name, int tribe, void *typed, int nation)
{
    (void)typed;
    burn_a_mission(name, tribe, nation);
    return 0;
}

static int mission_burned_without_a_text(void *name, int tribe, void *typed, int nation)
{
    (void)name;
    (void)typed;
    burn_a_mission(0, tribe, nation);
    return 0;
}

static void run_mission_burned_cases(void) { run_popup_ask_cases(mission_burned_with_a_text); }

static void run_mission_burned_without_a_text_cases(void)
{
    run_popup_ask_cases(mission_burned_without_a_text);
}

/* piss_off
 * Run as tribe_burn_missions' runner runs it, the tribe given as the case's letters and the
 * European power, one of the four, as its flags. The burn's case goes on with the alarm's
 * own case:
 * case:   the change in alarm and the tribe's alarm at the power (16-bit each); the tribe's
 *         treaty with the power, the power's with the tribe, the power's third byte of
 *         founding fathers and the level of difficulty (one byte each); the generator's state
 *         (32-bit); each settlement's anger at the power (16-bit each). Every other tribe and
 *         power byte is nought.
 * answer: before popup_ask's answer, the settlements' mission bytes; the tribe's alarm at
 *         the power (16-bit); the two treaties (one byte each); each settlement's anger at the
 *         power (16-bit each); the generator's state (32-bit). */
#define TRIBE_RECORDS 8
#define FIRST_TRIBE_NATION 4

struct alarm_case {
    i16 change;
    i16 anger;
    unsigned char tribe_treaty;
    unsigned char power_treaty;
    unsigned char third_fathers_byte;
    unsigned char difficulty;
    u32 generator_state;
    i16 settlement_angers[BURNED_SETTLEMENTS];
} __attribute__((packed));

static unsigned char *treaty_of_power_with(int nation, int tribe)
{
    return (unsigned char *)&g_nations[nation] + NATION_TREATIES + FIRST_TRIBE_NATION + tribe;
}

static int alarm_raised(void *name, int tribe, void *typed, int nation)
{
    struct alarm_case alarm;
    u32 state;
    int index;

    (void)name;
    (void)typed;
    read_and_set_up_the_burn();
    if (!read_exactly(&alarm, sizeof alarm))
        exit(1);
    __builtin_memset(g_tribes, 0, TRIBE_RECORDS * sizeof g_tribes[0]);
    __builtin_memset(g_nations, 0, 4 * sizeof g_nations[0]);
    g_tribes[tribe].anger[nation] = alarm.anger;
    g_tribes[tribe].b3a[nation] = alarm.tribe_treaty;
    *treaty_of_power_with(nation, tribe) = alarm.power_treaty;
    g_nations[nation].father_bits[2] = alarm.third_fathers_byte;
    g_game.difficulty = alarm.difficulty;
    generator_state = alarm.generator_state;
    for (index = 0; index < BURNED_SETTLEMENTS; index++)
        g_settlements[index].anger[nation] = alarm.settlement_angers[index];
    piss_off(tribe, nation, alarm.change, 0);
    write_the_missions();
    write_exactly(&g_tribes[tribe].anger[nation], 2);
    write_exactly(&g_tribes[tribe].b3a[nation], 1);
    write_exactly(treaty_of_power_with(nation, tribe), 1);
    for (index = 0; index < BURNED_SETTLEMENTS; index++)
        write_exactly(&g_settlements[index].anger[nation], 2);
    state = (u32)generator_state;
    write_exactly(&state, 4);
    return 0;
}

static void run_piss_off_cases(void) { run_popup_ask_cases(alarm_raised); }

/* village_anger
 * Run as popup_ask's runner runs its routines, the settlement given as the case's letters,
 * and its flags 1 to ask for the threat's strength and 0 not to. The case goes on with the
 * village's own case:
 * case:   the map's width and height (16-bit each); each square's terrain, feature and
 *         continent bytes, plane by plane (VILLAGE_MAP_BYTES each); for each of
 *         VILLAGE_SETTLEMENTS settlements, its column, row, owner and mission (one byte each);
 *         each tribe's level (one byte each); each unit kind's attack (one byte each); how
 *         many colonies the game counts (16-bit); for each of VILLAGE_COLONIES colonies its
 *         column, row, power and colonists and its BUILDING_BIT_BYTES bytes of buildings (one
 *         byte each); how many units the game counts (16-bit); for each of VILLAGE_UNITS units
 *         its column, row, owner byte and kind (one byte each) and the units above and below
 *         it (16-bit each); each power's control byte and third byte of founding fathers
 *         (one byte each); the level of difficulty (one byte). The squares around a settlement
 *         are the ring do_rivers' runner sets, and the text pool holds SEARCH_POOL's texts,
 *         the first the adjective of every power.
 * answer: before popup_ask's answer, the threat's strength (16-bit), STRENGTH_NOT_ASKED when
 *         it is not asked for. */
#define VILLAGE_MAP_BYTES 144
#define VILLAGE_SETTLEMENTS 2
#define VILLAGE_COLONIES 4
#define VILLAGE_UNITS 6
#define UNIT_KINDS_ARMED 23
#define BUILDING_BIT_BYTES 6
#define STRENGTH_NOT_ASKED 0x7777

struct village_settlement {
    unsigned char x;
    unsigned char y;
    unsigned char owner;
    signed char mission;
} __attribute__((packed));

struct village_colony {
    unsigned char x;
    unsigned char y;
    unsigned char nation;
    signed char colonists;
    signed char buildings[BUILDING_BIT_BYTES];
} __attribute__((packed));

struct village_unit {
    unsigned char x;
    unsigned char y;
    unsigned char owner;
    unsigned char kind;
    i16 above;
    i16 below;
} __attribute__((packed));

struct village_case {
    i16 width;
    i16 height;
    unsigned char planes[3][VILLAGE_MAP_BYTES];
    struct village_settlement settlements[VILLAGE_SETTLEMENTS];
    unsigned char tribe_levels[TRIBE_RECORDS];
    unsigned char attacks[UNIT_KINDS_ARMED];
    i16 colony_count;
    struct village_colony colonies[VILLAGE_COLONIES];
    i16 unit_count;
    struct village_unit units[VILLAGE_UNITS];
    unsigned char controls[4];
    unsigned char third_fathers_bytes[4];
    unsigned char difficulty;
} __attribute__((packed));

static struct village_case village_given;
static unsigned char village_planes[4][VILLAGE_MAP_BYTES];

static void set_up_the_village(void)
{
    int index;

    if (!read_exactly(&village_given, sizeof village_given))
        exit(1);
    __builtin_memset(village_planes, 0, sizeof village_planes);
    __builtin_memcpy(village_planes, village_given.planes, sizeof village_given.planes);
    g_plane0 = village_planes[0];
    g_plane1 = village_planes[1];
    g_plane2 = village_planes[2];
    g_plane3 = village_planes[3];
    g_map_size.w = village_given.width;
    g_map_size.h = village_given.height;
    __builtin_memcpy(g_ring_dx, ring_columns, RING_STEPS);
    __builtin_memcpy(g_ring_dy, ring_rows, RING_STEPS);
    serve_the_search_pool();
    __builtin_memset(g_settlements, 0, VILLAGE_SETTLEMENTS * sizeof g_settlements[0]);
    for (index = 0; index < VILLAGE_SETTLEMENTS; index++) {
        g_settlements[index].x = village_given.settlements[index].x;
        g_settlements[index].y = village_given.settlements[index].y;
        g_settlements[index].owner = village_given.settlements[index].owner;
        g_settlements[index].mission = village_given.settlements[index].mission;
    }
    __builtin_memset(g_tribes, 0, TRIBE_RECORDS * sizeof g_tribes[0]);
    for (index = 0; index < TRIBE_RECORDS; index++)
        g_tribes[index].level = village_given.tribe_levels[index];
    for (index = 0; index < UNIT_KINDS_ARMED; index++)
        g_unit_types[index].attack = village_given.attacks[index];
    __builtin_memset(g_colonies, 0, VILLAGE_COLONIES * sizeof g_colonies[0]);
    g_game.colony_count = village_given.colony_count;
    for (index = 0; index < VILLAGE_COLONIES; index++) {
        g_colonies[index].x = village_given.colonies[index].x;
        g_colonies[index].y = village_given.colonies[index].y;
        g_colonies[index].nation = village_given.colonies[index].nation;
        g_colonies[index].pop = village_given.colonies[index].colonists;
        __builtin_memcpy(g_colonies[index].flags, village_given.colonies[index].buildings,
                         BUILDING_BIT_BYTES);
    }
    __builtin_memset(g_units, 0, VILLAGE_UNITS * sizeof g_units[0]);
    g_game.unit_count = village_given.unit_count;
    for (index = 0; index < VILLAGE_UNITS; index++) {
        g_units[index].x = village_given.units[index].x;
        g_units[index].y = village_given.units[index].y;
        g_units[index].flags = village_given.units[index].owner;
        g_units[index].type = village_given.units[index].kind;
        g_units[index].link = village_given.units[index].above;
        g_units[index].link2 = village_given.units[index].below;
    }
    __builtin_memset(g_nations, 0, 4 * sizeof g_nations[0]);
    for (index = 0; index < 4; index++) {
        g_nation_adjective[index] = 0;
        g_nation_text[index].control = village_given.controls[index];
        g_nations[index].father_bits[2] = village_given.third_fathers_bytes[index];
    }
    g_game.difficulty = village_given.difficulty;
}

static int village_threatened(void *name, int settlement, void *typed, int is_strength_asked)
{
    int strength = STRENGTH_NOT_ASKED;
    i16 written;
    int power;

    (void)name;
    (void)typed;
    set_up_the_village();
    power = village_anger(settlement, is_strength_asked ? &strength : 0);
    written = (i16)strength;
    write_exactly(&written, 2);
    return power;
}

static void run_village_anger_cases(void) { run_popup_ask_cases(village_threatened); }

/* menaced
 * Run as village_anger's runner runs it, the square given as the case's letters, its column
 * in the low byte and its row in the high byte, and the nation as the flags' low byte, signed,
 * whether tribes are asked about in their high byte. The village's case goes on with the
 * threat's own case, and the steps to the eight neighbours are compass_columns and
 * compass_rows:
 * case:   each tribe's anger at each power, and each settlement's (16-bit each); each unit's
 *         home settlement (one byte each); the colony's power noted before (16-bit).
 * answer: before popup_ask's answer, the colony's power noted (16-bit). */
struct menace_case {
    i16 tribe_angers[TRIBE_RECORDS][4];
    i16 settlement_angers[VILLAGE_SETTLEMENTS][4];
    signed char homes[VILLAGE_UNITS];
    i16 adjacent_colony_nation;
} __attribute__((packed));

static int menaced_asked(void *name, int square, void *typed, int flags)
{
    struct menace_case threat;
    int index;
    int power;
    int threatening;

    (void)name;
    (void)typed;
    set_up_the_village();
    if (!read_exactly(&threat, sizeof threat))
        exit(1);
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    for (index = 0; index < TRIBE_RECORDS; index++)
        for (power = 0; power < 4; power++)
            g_tribes[index].anger[power] = threat.tribe_angers[index][power];
    for (index = 0; index < VILLAGE_SETTLEMENTS; index++)
        for (power = 0; power < 4; power++)
            g_settlements[index].anger[power] = threat.settlement_angers[index][power];
    for (index = 0; index < VILLAGE_UNITS; index++)
        g_units[index].home = threat.homes[index];
    g_adjacent_colony_nation = threat.adjacent_colony_nation;
    threatening = menaced(square & 0xff, (square >> 8) & 0xff, (signed char)flags, flags >> 8);
    write_i16((i16)g_adjacent_colony_nation);
    return threatening;
}

static void run_menaced_cases(void) { run_popup_ask_cases(menaced_asked); }

/* indian_village
 * Run as village_anger's runner runs it, the settlement given as the case's letters. The
 * village's case goes on with the turn's own:
 * case:   for each settlement its flags, size and growth (one byte each) and its anger at
 *         each power (16-bit each); for each tribe its muskets (one byte), horses (16-bit),
 *         calm towards each power (one byte each), alarm at each power (16-bit each) and
 *         treaty bytes with each power (one byte each); the treaty bytes of each power with
 *         every nation (TURN_TREATY_BYTES each); each power's fourth byte of founding
 *         fathers; how many units the game counts, the game's flags and the turn (16-bit
 *         each); the generator's state (32-bit).
 * answer: before popup_ask's answer, the settlements' and the tribes' records; how many
 *         units the game counts (16-bit) and the first TURN_UNITS units' records; the
 *         feature and site planes; the settlement and the tribe current (16-bit each); the
 *         generator's state (32-bit).
 */
extern void indian_village(int s);

#define TURN_TREATY_BYTES 12
#define TURN_TREATIES_AT 0x34
#define TURN_UNITS 8

struct turn_settlement {
    unsigned char flags;
    unsigned char size;
    signed char growth;
    i16 angers[4];
} __attribute__((packed));

struct turn_tribe {
    signed char muskets;
    i16 horses;
    signed char calm[4];
    i16 alarms[4];
    unsigned char treaties[4];
} __attribute__((packed));

struct village_turn_case {
    struct turn_settlement settlements[VILLAGE_SETTLEMENTS];
    struct turn_tribe tribes[TRIBE_RECORDS];
    unsigned char power_treaties[4][TURN_TREATY_BYTES];
    unsigned char fourth_fathers_bytes[4];
    i16 unit_count;
    i16 game_flags;
    i16 turn;
    u32 generator_state;
} __attribute__((packed));

static int village_turned(void *name, int settlement, void *typed, int kind)
{
    struct village_turn_case turn;
    int index;
    int power;
    u32 state;

    (void)name;
    (void)typed;
    (void)kind;
    __builtin_memset(g_units, 0, TURN_UNITS * sizeof g_units[0]);
    set_up_the_village();
    if (!read_exactly(&turn, sizeof turn))
        exit(1);
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    for (index = 0; index < VILLAGE_SETTLEMENTS; index++) {
        g_settlements[index].flags = turn.settlements[index].flags;
        g_settlements[index].size = turn.settlements[index].size;
        g_settlements[index].growth = turn.settlements[index].growth;
        for (power = 0; power < 4; power++)
            g_settlements[index].anger[power] = turn.settlements[index].angers[power];
    }
    for (index = 0; index < TRIBE_RECORDS; index++) {
        g_tribes[index].muskets = turn.tribes[index].muskets;
        g_tribes[index].horses = turn.tribes[index].horses;
        for (power = 0; power < 4; power++) {
            g_tribes[index].calm[power] = turn.tribes[index].calm[power];
            g_tribes[index].anger[power] = turn.tribes[index].alarms[power];
            g_tribes[index].b3a[power] = turn.tribes[index].treaties[power];
        }
    }
    for (power = 0; power < 4; power++) {
        __builtin_memcpy((unsigned char *)&g_nations[power] + TURN_TREATIES_AT,
                         turn.power_treaties[power], TURN_TREATY_BYTES);
        g_nations[power].father_bits[3] = turn.fourth_fathers_bytes[power];
    }
    g_game.unit_count = turn.unit_count;
    g_game.game_flags = turn.game_flags;
    g_game.turn_counter = turn.turn;
    generator_state = turn.generator_state;
    indian_village(settlement);
    write_exactly(g_settlements, VILLAGE_SETTLEMENTS * sizeof g_settlements[0]);
    write_exactly(g_tribes, TRIBE_RECORDS * sizeof g_tribes[0]);
    write_i16(g_game.unit_count);
    write_exactly(g_units, TURN_UNITS * sizeof g_units[0]);
    write_exactly(village_planes[1], VILLAGE_MAP_BYTES);
    write_exactly(village_planes[3], VILLAGE_MAP_BYTES);
    write_i16((i16)g_cur_settlement);
    write_i16((i16)g_cur_tribe);
    state = (u32)generator_state;
    write_exactly(&state, 4);
    return 0;
}

static void run_indian_village_cases(void) { run_popup_ask_cases(village_turned); }

/* MainWin_CanClose
 * Run as popup_ask's runner runs it, with the quit flag cleared first.
 * answer: the routine's answer, with QUIT_NOTED added when the quit flag is set after it. */
#define QUIT_NOTED 0x10

static int closing_asked(void *name, int chosen, void *typed, int kind)
{
    int can_close;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    g_quit_flag = 0;
    can_close = MainWin_CanClose();
    return can_close + (g_quit_flag ? QUIT_NOTED : 0);
}

static void run_main_win_can_close_cases(void) { run_popup_ask_cases(closing_asked); }

/* coronado_colony
 * Run as village_anger's runner runs it, the colony given as the case's letters and the power
 * as its flags. The village's case goes on with the sight's own case:
 * case:   the site plane (VILLAGE_MAP_BYTES); for each colony, the bytes of its population
 *         and of its buildings each power has seen (four each).
 * answer: before popup_ask's answer, the site plane and the colonies' bytes seen. */
#define SEEN_BYTES 4

struct sight_case {
    unsigned char sites[VILLAGE_MAP_BYTES];
    unsigned char seen[VILLAGE_COLONIES][2][SEEN_BYTES];
} __attribute__((packed));

static int colony_sighted(void *name, int colony, void *typed, int nation)
{
    struct sight_case sight;
    int index;

    (void)name;
    (void)typed;
    set_up_the_village();
    if (!read_exactly(&sight, sizeof sight))
        exit(1);
    __builtin_memcpy(village_planes[3], sight.sites, VILLAGE_MAP_BYTES);
    for (index = 0; index < VILLAGE_COLONIES; index++) {
        __builtin_memcpy(g_colonies[index].hist_pop, sight.seen[index][0], SEEN_BYTES);
        __builtin_memcpy(g_colonies[index].hist_bld, sight.seen[index][1], SEEN_BYTES);
    }
    coronado_colony(colony, nation);
    write_exactly(village_planes[3], VILLAGE_MAP_BYTES);
    for (index = 0; index < VILLAGE_COLONIES; index++) {
        write_exactly(g_colonies[index].hist_pop, SEEN_BYTES);
        write_exactly(g_colonies[index].hist_bld, SEEN_BYTES);
    }
    return 0;
}

static void run_coronado_colony_cases(void) { run_popup_ask_cases(colony_sighted); }

/* find_beach
 * Run as village_anger's runner runs it, the case's letters and flags unused. The village's
 * case goes on with the beach's own:
 * case:   the site plane (VILLAGE_MAP_BYTES); each power's treaty with each power and each
 *         terrain's defence (one byte each); each body of land's size (16-bit each), its
 *         settlements and each power's colonies on it (one byte each); the nation, the
 *         column and row, whether open land counts and whether the unit is artillery (16-bit
 *         each). The squares one step away are the compass's.
 * answer: the direction found, as popup_ask's answer. */
#define BEACH_TERRAINS 29
#define BEACH_REGIONS 16

struct beach_case {
    unsigned char sites[VILLAGE_MAP_BYTES];
    unsigned char treaties[4][4];
    unsigned char terrain_defences[BEACH_TERRAINS];
    i16 region_sizes[BEACH_REGIONS];
    unsigned char region_settlements[BEACH_REGIONS];
    unsigned char region_colonies[4][BEACH_REGIONS];
    i16 arguments[5];
} __attribute__((packed));

static int beach_found(void *name, int chosen, void *typed, int kind)
{
    struct beach_case beach;
    int index;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_village();
    if (!read_exactly(&beach, sizeof beach))
        exit(1);
    __builtin_memcpy(village_planes[3], beach.sites, VILLAGE_MAP_BYTES);
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    for (index = 0; index < 4; index++)
        __builtin_memcpy(g_nations[index].rel, beach.treaties[index], 4);
    for (index = 0; index < BEACH_TERRAINS; index++)
        g_terrain_rows[index].defence = beach.terrain_defences[index];
    __builtin_memcpy(g_region_size, beach.region_sizes, sizeof beach.region_sizes);
    __builtin_memcpy(g_region_settlements, beach.region_settlements,
                     sizeof beach.region_settlements);
    __builtin_memcpy(g_region_colony_count, beach.region_colonies, sizeof beach.region_colonies);
    return find_beach(beach.arguments[0], beach.arguments[1], beach.arguments[2],
                      beach.arguments[3], beach.arguments[4]);
}

static void run_find_beach_cases(void) { run_popup_ask_cases(beach_found); }

/* set_field
 * Run as village_anger's runner runs it, the place of the colony screen's map given as the
 * case's letters (its column) and flags (its row). The village's case goes on with the
 * field's own case:
 * case:   the colonist put there (one byte); whether colonists are only tried (one byte); the
 *         current colony (one byte); each place's claim, by column and then row (one byte
 *         each); each power's gold (32-bit) and founding fathers (four bytes); how many
 *         settlements the game counts, the nation whose turn it is, the scenery seed and the
 *         bonus resource of every kind of terrain (16-bit each); each power's colonists, each
 *         tribe's land sold and each settlement's flags (one byte each); each tribe's alarm at
 *         each power (16-bit each); the generator's state (32-bit). Settlement 0 and its
 *         tribe are current.
 * answer: before popup_ask's answer, the current colony's workplaces (one byte each); the
 *         feature and continent planes; the claims; each tribe's land sold (one byte each);
 *         each power's gold (32-bit); each tribe's alarm at each power (16-bit each); each
 *         settlement's mission (one byte each); the generator's state (32-bit); the current
 *         settlement and the distance last found (16-bit each). */
#define COLONY_MAP_SIDE 5
#define WORKPLACES 20
#define FATHER_BYTES 4

struct field_case {
    signed char colonist;
    unsigned char is_trial;
    unsigned char colony;
    signed char claims[COLONY_MAP_SIDE][COLONY_MAP_SIDE];
    i32 gold[4];
    unsigned char father_bits[4][FATHER_BYTES];
    i16 settlement_count;
    i16 turn_nation;
    i16 scenery_seed;
    i16 bonus_resource;
    unsigned char populations[4];
    unsigned char land_sales[TRIBE_RECORDS];
    unsigned char settlement_flags[VILLAGE_SETTLEMENTS];
    i16 angers[TRIBE_RECORDS][4];
    u32 generator_state;
} __attribute__((packed));

static void set_up_the_field(struct field_case *given)
{
    struct field_case field = *given;
    int index;
    int nation;

    __builtin_memcpy(g_tile_tribe, field.claims, sizeof field.claims);
    g_trial_placement = (char)field.is_trial;
    for (nation = 0; nation < 4; nation++) {
        g_nations[nation].gold = field.gold[nation];
        __builtin_memcpy(g_nations[nation].father_bits, field.father_bits[nation], FATHER_BYTES);
        g_nation_population[nation] = field.populations[nation];
    }
    g_game.settlement_count = field.settlement_count;
    g_game.turn_nation = field.turn_nation;
    g_scenery_seed = field.scenery_seed;
    for (index = 0; index < 32; index++)
        g_terrain_bonus[index] = field.bonus_resource;
    for (index = 0; index < TRIBE_RECORDS; index++) {
        g_tribes[index].count = field.land_sales[index];
        for (nation = 0; nation < 4; nation++)
            g_tribes[index].anger[nation] = field.angers[index][nation];
    }
    for (index = 0; index < VILLAGE_SETTLEMENTS; index++)
        g_settlements[index].flags = field.settlement_flags[index];
    generator_state = field.generator_state;
    g_nearest_dist = 0;
    set_colony(field.colony);
    set_village(0);
}

static void write_the_field(void)
{
    int index;
    int nation;
    i16 number;
    u32 state;

    write_exactly(g_cur_colony_rec->slots, WORKPLACES);
    write_exactly(village_planes[1], VILLAGE_MAP_BYTES);
    write_exactly(village_planes[2], VILLAGE_MAP_BYTES);
    write_exactly(g_tile_tribe, sizeof g_tile_tribe);
    for (index = 0; index < TRIBE_RECORDS; index++)
        write_exactly(&g_tribes[index].count, 1);
    for (nation = 0; nation < 4; nation++) {
        i32 gold = (i32)g_nations[nation].gold;
        write_exactly(&gold, 4);
    }
    for (index = 0; index < TRIBE_RECORDS; index++)
        write_exactly(g_tribes[index].anger, 4 * sizeof(i16));
    for (index = 0; index < VILLAGE_SETTLEMENTS; index++)
        write_exactly(&g_settlements[index].mission, 1);
    state = (u32)generator_state;
    write_exactly(&state, 4);
    number = (i16)g_cur_settlement;
    write_exactly(&number, 2);
    number = (i16)g_nearest_dist;
    write_exactly(&number, 2);
}

static void read_the_field(struct field_case *field)
{
    set_up_the_village();
    if (!read_exactly(field, sizeof *field))
        exit(1);
}

static int field_set(void *name, int column, void *typed, int row)
{
    struct field_case field;

    (void)name;
    (void)typed;
    read_the_field(&field);
    set_up_the_field(&field);
    set_field(column, row, field.colonist);
    write_the_field();
    return 0;
}

static void run_set_field_cases(void) { run_popup_ask_cases(field_set); }

/* pick_up_colonist
 * Run as set_field's runner runs it, the colonist given as the case's letters. The field's
 * case goes on with the current colony's workplaces (one byte each), put in place of those
 * the colony would have; the answer is set_field's. */
static int colonist_picked_up(void *name, int colonist, void *typed, int flags)
{
    struct field_case field;

    (void)name;
    (void)typed;
    (void)flags;
    read_the_field(&field);
    set_up_the_field(&field);
    if (!read_exactly(g_cur_colony_rec->slots, WORKPLACES))
        exit(1);
    pick_up_colonist(colonist);
    write_the_field();
    return 0;
}

static void run_pick_up_colonist_cases(void) { run_popup_ask_cases(colonist_picked_up); }

/* pick_up_invalid_colonists
 * Run as pick_up_colonist's runner runs it, the case's letters and flags unused. The case
 * goes on with the colony screen's grid marks, by column and then row (one byte each); the
 * answer is set_field's. */
extern void pick_up_invalid_colonists(void);

static int invalid_colonists_picked_up(void *name, int chosen, void *typed, int flags)
{
    struct field_case field;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)flags;
    read_the_field(&field);
    set_up_the_field(&field);
    if (!read_exactly(g_cur_colony_rec->slots, WORKPLACES) ||
        !read_exactly(g_grid_marks, sizeof g_grid_marks))
        exit(1);
    pick_up_invalid_colonists();
    write_the_field();
    return 0;
}

static void run_pick_up_invalid_colonists_cases(void)
{
    run_popup_ask_cases(invalid_colonists_picked_up);
}

/* preassign_colonist_to_field
 * Run as set_field's runner runs it, the case's letters and flags unused. The field's case
 * goes on with the colonist's own:
 * case:   the current colony's whole record, put in place of the one the field's case
 *         made; its nation's flags and tax rate and the last tribe's adjective's high byte
 *         (one byte each); each building's greater building and upkeep, each job's
 *         building and paired job (one byte each); the modulus the terrain's facts are
 *         reduced by (16-bit); the fields reached at each state of the colony's map and
 *         each place's mark, by column and then row (one byte each); each unit kind's
 *         defence; each power's prices; each power's defence on every body of land and
 *         its land units' defence; each tribe's strength on every body of land and its
 *         strength (one byte each); each power's rank, the player's power, the turn,
 *         whether the computer manages the colony, the colonist and the job wanted
 *         (16-bit each). The terrain's facts hold their pattern, each byte reduced.
 * answer: before popup_ask's answer, what set_field's runner writes; the current colony's
 *         record; what is made, what is used, the deficits and the shortfalls, twenty
 *         numbers each; the colony square's food, goods and amount, the catch, the rolls
 *         counted and the bells the press adds (one byte each); the best amount and score,
 *         whether colonists are only tried and whether the colony was left empty (16-bit
 *         each). */
extern int preassign_colonist_to_field(int colonist, int want);

#define PREASSIGN_BUILDINGS 42
#define PREASSIGN_JOBS 19
#define PREASSIGN_VALUED_GOODS 16
#define PREASSIGN_UNIT_KINDS 24
#define PREASSIGN_MAP_STATES 4
#define PREASSIGN_REGIONS 16
#define PREASSIGN_LAST_TRIBE 7
#define PREASSIGN_ADJECTIVE_HIGH_BYTE 3
#define PREASSIGN_TERRAIN_FACTS_BYTES (29 * 16)
#define PREASSIGN_TERRAIN_FACTS_SALT 293
#define PREASSIGN_TALLIED_GOODS 20
#define PREASSIGN_TALLY_BEFORE 400
#define PREASSIGN_BYTE_BEFORE 0x77
#define PREASSIGN_FIGURE_BEFORE 0x7777

struct preassign_case {
    Colony colony;
    unsigned char nation_flags;
    signed char tax;
    unsigned char last_tribe_adjective_high_byte;
    signed char greater_buildings[PREASSIGN_BUILDINGS];
    signed char upkeeps[PREASSIGN_BUILDINGS];
    signed char building_of_job[PREASSIGN_JOBS];
    signed char paired_jobs[PREASSIGN_JOBS];
    i16 yield_modulus;
    unsigned char fields_reached[PREASSIGN_MAP_STATES];
    signed char grid_marks[COLONY_MAP_SIDE][COLONY_MAP_SIDE];
    unsigned char defences[PREASSIGN_UNIT_KINDS];
    unsigned char goods_values[4][PREASSIGN_VALUED_GOODS];
    unsigned char region_defences[4];
    unsigned char defence_strengths[4];
    unsigned char tribe_region_strengths[TRIBE_RECORDS];
    unsigned char tribe_strengths[TRIBE_RECORDS];
    u16 ranks[4];
    i16 player_nation;
    i16 turn;
    i16 is_managed_by_computer;
    i16 arguments[2];
} __attribute__((packed));

static void set_up_the_preassignment(const struct preassign_case *given)
{
    int index;
    int nation = given->colony.nation;

    *g_cur_colony_rec = given->colony;
    g_nations[nation].flags = given->nation_flags;
    g_nations[nation].tax = given->tax;
    ((unsigned char *)&g_tribe[PREASSIGN_LAST_TRIBE])[PREASSIGN_ADJECTIVE_HIGH_BYTE] =
        given->last_tribe_adjective_high_byte;
    for (index = 0; index < PREASSIGN_BUILDINGS; index++) {
        g_buildings[index].next_level = given->greater_buildings[index];
        g_buildings[index].upkeep = given->upkeeps[index];
    }
    __builtin_memcpy(g_building_of_job, given->building_of_job, PREASSIGN_JOBS);
    __builtin_memcpy(g_paired_job, given->paired_jobs, PREASSIGN_JOBS);
    fill_with_pattern(g_terrain_rows, PREASSIGN_TERRAIN_FACTS_BYTES, PREASSIGN_TERRAIN_FACTS_SALT);
    for (index = 0; index < PREASSIGN_TERRAIN_FACTS_BYTES; index++)
        ((unsigned char *)g_terrain_rows)[index] %= given->yield_modulus;
    __builtin_memcpy(g_ring_tile_count, given->fields_reached, PREASSIGN_MAP_STATES);
    __builtin_memcpy(g_grid_marks, given->grid_marks, sizeof g_grid_marks);
    for (index = 0; index < PREASSIGN_UNIT_KINDS; index++)
        g_unit_types[index].defence = given->defences[index];
    for (index = 0; index < 4; index++) {
        __builtin_memcpy(g_goods_value[index], given->goods_values[index], PREASSIGN_VALUED_GOODS);
        __builtin_memset(g_nation_region[index], given->region_defences[index], PREASSIGN_REGIONS);
        g_nation_land_strength[index] = given->defence_strengths[index];
        g_rank[index] = given->ranks[index];
    }
    for (index = 0; index < TRIBE_RECORDS; index++) {
        __builtin_memset(g_tribe_region[index], given->tribe_region_strengths[index],
                         PREASSIGN_REGIONS);
        g_tribe_strength[index] = given->tribe_strengths[index];
    }
    g_game.player_nation = given->player_nation;
    g_game.turn_counter = given->turn;
    g_ai_managing_colony = given->is_managed_by_computer;
    for (index = 0; index < PREASSIGN_TALLIED_GOODS; index++) {
        g_prod[index] = PREASSIGN_TALLY_BEFORE + index;
        g_consumption[index] = PREASSIGN_TALLY_BEFORE + index;
        g_deficit[index] = PREASSIGN_TALLY_BEFORE + index;
        g_shortfall[index] = PREASSIGN_TALLY_BEFORE + index;
    }
    g_center_food = PREASSIGN_BYTE_BEFORE;
    g_center_kind = PREASSIGN_BYTE_BEFORE;
    g_center_amount = PREASSIGN_BYTE_BEFORE;
    g_fish_food = PREASSIGN_BYTE_BEFORE;
    g_depletion_rolls = PREASSIGN_BYTE_BEFORE;
    g_bells_extra = PREASSIGN_BYTE_BEFORE;
    g_best_job_amount = PREASSIGN_FIGURE_BEFORE;
    g_best_job_score = PREASSIGN_FIGURE_BEFORE;
    g_abandon_flag = 0;
}

static void write_preassign_tally(const int *tally)
{
    int goods;

    for (goods = 0; goods < PREASSIGN_TALLIED_GOODS; goods++)
        write_i16(tally[goods]);
}

static void read_the_preassignment(struct preassign_case *given)
{
    struct field_case field;

    read_the_field(&field);
    set_up_the_field(&field);
    if (!read_exactly(given, sizeof *given))
        exit(1);
    set_up_the_preassignment(given);
}

static void write_the_preassignment(void)
{
    write_the_field();
    write_exactly(g_cur_colony_rec, sizeof *g_cur_colony_rec);
    write_preassign_tally(g_prod);
    write_preassign_tally(g_consumption);
    write_preassign_tally(g_deficit);
    write_preassign_tally(g_shortfall);
    write_exactly(&g_center_food, 1);
    write_exactly(&g_center_kind, 1);
    write_exactly(&g_center_amount, 1);
    write_exactly(&g_fish_food, 1);
    write_exactly(&g_depletion_rolls, 1);
    write_exactly(&g_bells_extra, 1);
    write_i16(g_best_job_amount);
    write_i16(g_best_job_score);
    write_i16(g_trial_placement);
    write_i16(g_abandon_flag);
}

static int colonist_preassigned(void *name, int chosen, void *typed, int kind)
{
    struct preassign_case given;
    int answer;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    read_the_preassignment(&given);
    answer = preassign_colonist_to_field(given.arguments[0], given.arguments[1]);
    write_the_preassignment();
    return answer;
}

static void run_preassign_colonist_to_field_cases(void)
{
    run_popup_ask_cases(colonist_preassigned);
}

/* preassign_colonists_to_fields
 * Run as preassign_colonist_to_field's runner runs it, on the same case, whose colonist and
 * job wanted go unused.
 * answer: before popup_ask's answer, what preassign_colonist_to_field's runner writes. */
static int colonists_preassigned(void *name, int chosen, void *typed, int kind)
{
    struct preassign_case given;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    read_the_preassignment(&given);
    preassign_colonists_to_fields();
    write_the_preassignment();
    return 0;
}

static void run_preassign_colonists_to_fields_cases(void)
{
    run_popup_ask_cases(colonists_preassigned);
}

/* europe_adjust_prices
 * Run as popup_ask's runner runs its routines, the one goods moved given as the case's
 * letters and whether prices are reset as its flags. The case goes on with the market's own
 * case:
 * case:   the current power, the year and the turn (16-bit each); the level of difficulty
 *         and each power's control byte (one byte each); the market's own sales of each goods
 *         (16-bit each); each power's sales of each goods (32-bit each); the current power's
 *         price (one byte) and pressure (16-bit) for each goods; for each goods its least and
 *         most price, rise, fall and drift (one byte each). The text pool holds SEARCH_POOL's
 *         texts: each goods' name and each power's home port is the first for an even number
 *         and the second for an odd one, and each power's country the other.
 * answer: before popup_ask's answer, the market's own sales (16-bit each); the current
 *         power's prices (one byte each) and pressures (16-bit each); its goods' values (one
 *         byte each). */
#define MARKET_GOODS 16

struct market_goods {
    signed char least;
    signed char most;
    signed char rise;
    signed char fall;
    signed char drift;
} __attribute__((packed));

struct market_case {
    i16 nation;
    i16 year;
    i16 turn;
    unsigned char difficulty;
    unsigned char controls[4];
    i16 base_sales[MARKET_GOODS];
    i32 sold[4][MARKET_GOODS];
    signed char prices[MARKET_GOODS];
    i16 pressures[MARKET_GOODS];
    struct market_goods goods[MARKET_GOODS];
} __attribute__((packed));

static int prices_adjusted(void *name, int only, void *typed, int reset)
{
    struct market_case market;
    Nation *current;
    int index;
    int nation;

    (void)name;
    (void)typed;
    if (!read_exactly(&market, sizeof market))
        exit(1);
    serve_the_search_pool();
    __builtin_memset(g_nations, 0, 4 * sizeof g_nations[0]);
    for (nation = 0; nation < 4; nation++) {
        g_nation_text[nation].control = market.controls[nation];
        g_nation_name_word[nation] = nation % 2;
        g_nation_name[nation] = (nation + 1) % 2;
        for (index = 0; index < MARKET_GOODS; index++)
            g_nations[nation].sold[index] = market.sold[nation][index];
    }
    g_cur_nation = market.nation;
    g_cur_nation_rec = &g_nations[market.nation];
    current = g_cur_nation_rec;
    g_game.year = market.year;
    g_game.turn_counter = market.turn;
    g_game.difficulty = market.difficulty;
    for (index = 0; index < MARKET_GOODS; index++) {
        g_game.base_sales[index] = market.base_sales[index];
        current->price[index] = market.prices[index];
        current->drift[index] = market.pressures[index];
        g_goods[index].price_min = market.goods[index].least;
        g_goods[index].price_max = market.goods[index].most;
        g_goods[index].up = market.goods[index].rise;
        g_goods[index].down = market.goods[index].fall;
        g_goods[index].drift = market.goods[index].drift;
        g_goods_name_word[index] = index % 2;
        g_goods_value[market.nation][index] = 0;
    }
    europe_adjust_prices(reset, only);
    for (index = 0; index < MARKET_GOODS; index++) {
        i16 sales = (i16)g_game.base_sales[index];
        write_exactly(&sales, 2);
    }
    write_exactly(current->price, MARKET_GOODS);
    for (index = 0; index < MARKET_GOODS; index++) {
        i16 pressure = (i16)current->drift[index];
        write_exactly(&pressure, 2);
    }
    write_exactly(g_goods_value[market.nation], MARKET_GOODS);
    return 0;
}

static void run_europe_adjust_prices_cases(void) { run_popup_ask_cases(prices_adjusted); }

/* europe_init
 * Run as popup_ask's runner runs its routines; the case's letters and flags are not read,
 * and the run's ticks seed the generator. The case goes on with the start's own case:
 * case:   the level of difficulty and each power's control byte (one byte each); every byte
 *         of the four powers' records; for each goods its lowest and highest starting price
 *         and its least and most price (one byte each); the market's own sales of each goods
 *         (16-bit each).
 * answer: before popup_ask's answer, every byte of the four powers' records and the
 *         generator's state (32-bit). */
extern void europe_init(void);

struct europe_start_case {
    unsigned char difficulty;
    unsigned char controls[4];
    unsigned char nations[4][sizeof(Nation)];
    signed char goods[MARKET_GOODS][4];
    i16 base_sales[MARKET_GOODS];
} __attribute__((packed));

static int europe_started(void *name, int flags, void *typed, int kind)
{
    struct europe_start_case start;
    int index;
    int nation;

    (void)name;
    (void)flags;
    (void)typed;
    (void)kind;
    if (!read_exactly(&start, sizeof start))
        exit(1);
    __builtin_memcpy(g_nations, start.nations, sizeof start.nations);
    for (nation = 0; nation < 4; nation++)
        g_nation_text[nation].control = start.controls[nation];
    g_game.difficulty = start.difficulty;
    for (index = 0; index < MARKET_GOODS; index++) {
        g_goods[index].start_lo = start.goods[index][0];
        g_goods[index].start_hi = start.goods[index][1];
        g_goods[index].price_min = start.goods[index][2];
        g_goods[index].price_max = start.goods[index][3];
        g_game.base_sales[index] = start.base_sales[index];
    }
    europe_init();
    write_exactly(g_nations, sizeof start.nations);
    write_generator_state();
    return 0;
}

static void run_europe_init_cases(void) { run_popup_ask_cases(europe_started); }

/* raise_taxes
 * Run as popup_ask's runner runs its routines, the text of the announcement given as the
 * case's text and the change of the tax as its letters. The case goes on with the tax's own
 * case:
 * case:   the current power (16-bit); its tax (one byte); the goods it boycotts (16-bit);
 *         what it has traded of each goods (32-bit each); its control byte (one byte); how
 *         many colonies the game counts (16-bit); for each colony its power and its status
 *         (one byte each), its stock of each goods (16-bit each) and its bells (32-bit);
 *         whether tunes, the music of events and sounds are played, whether a change of tune
 *         was asked for, the tracks the player counts, the tune asked for, the tune playing,
 *         the mood and the mood before, and whether the game's disc and another disc are in
 *         the drive (16-bit each); the generator's state (32-bit). The text pool holds
 *         SEARCH_POOL's texts: each goods' name and each power's home port is the first for
 *         an even number and the second for an odd one, and each power's country the other.
 *         Colony N is named TAX_COLONY_NAMES[N].
 * answer: before popup_ask's answer, the power's tax (one byte) and boycotted goods (16-bit);
 *         each colony's stock of each goods (16-bit each) and bells (32-bit); whether a
 *         change of tune is still asked for, the notes of the game's disc and of another
 *         disc, the tune asked for, the tune playing, the mood, the mood before and the mood
 *         to come, how many calls were made on the players of the disc and of sounds, how
 *         many tracks were played and the last of them (16-bit each); the generator's state
 *         (32-bit); the line read last (TEXT_LINE_BYTES bytes). */
#define TAX_COLONIES 4
#define TAX_GOODS 16
#define TEXT_LINE_BYTES 80

/* The runtime library's absolute value of a long, as src/host/borland_rtl.c has it. */
__attribute__((weak)) long LABS(long value)
{
    return value < 0 ? -value : value;
}

extern int g_sound_event_music;
extern int g_sound_effects;
extern int g_music_change;
extern int g_pending_track;
extern int g_cur_track;
extern int g_prev_group;
extern i16 disc_tracks;
extern i16 player_calls_made;
extern i16 tracks_played;
extern i16 last_track_played;

static const char *const tax_colony_names[TAX_COLONIES] = {
    "Plymouth", "Jamestown", "Roanoke", "A name of twenty-three",
};

struct tax_colony {
    unsigned char nation;
    unsigned char status;
    i16 stock[TAX_GOODS];
    i32 bells;
} __attribute__((packed));

struct tax_case {
    i16 nation;
    signed char tax;
    i16 boycott;
    i32 traded[TAX_GOODS];
    unsigned char control;
    i16 colony_count;
    struct tax_colony colonies[TAX_COLONIES];
    i16 music;
    i16 event_music;
    i16 effects;
    i16 change;
    i16 tracks;
    i16 pending;
    i16 playing;
    i16 mood;
    i16 mood_before;
    i16 game_disc;
    i16 other_disc;
    u32 generator_state;
} __attribute__((packed));

static void set_up_the_music(const struct tax_case *tax)
{
    g_sound_music = tax->music;
    g_sound_event_music = tax->event_music;
    g_sound_effects = tax->effects;
    g_music_change = tax->change;
    disc_tracks = tax->tracks;
    g_pending_track = tax->pending;
    g_cur_track = tax->playing;
    g_mood = tax->mood;
    g_next_mood = 0;
    g_prev_group = tax->mood_before;
    g_cd_is_game_disc = tax->game_disc;
    g_cd_wrong_disc = tax->other_disc;
    player_calls_made = 0;
    tracks_played = 0;
    last_track_played = 0;
}

static void write_the_music(void)
{
    write_i16(g_music_change);
    write_i16(g_cd_is_game_disc);
    write_i16(g_cd_wrong_disc);
    write_i16(g_pending_track);
    write_i16(g_cur_track);
    write_i16(g_mood);
    write_i16(g_prev_group);
    write_i16(g_next_mood);
    write_i16(player_calls_made);
    write_i16(tracks_played);
    write_i16(last_track_played);
}

/* Sets up the power, its colonies and the music as raise_taxes's case gives them. */
static void set_up_the_tax_case(const struct tax_case *given)
{
    struct tax_case tax = *given;
    Nation *current;
    int index;
    int nation;
    int colony;

    serve_the_search_pool();
    __builtin_memset(g_nations, 0, 4 * sizeof g_nations[0]);
    for (nation = 0; nation < 4; nation++) {
        g_nation_text[nation].control = 1;
        g_nation_name_word[nation] = nation % 2;
        g_nation_name[nation] = (nation + 1) % 2;
    }
    g_nation_text[tax.nation].control = (signed char)tax.control;
    g_cur_nation = tax.nation;
    g_cur_nation_rec = &g_nations[tax.nation];
    current = g_cur_nation_rec;
    current->tax = tax.tax;
    current->boycott = tax.boycott;
    for (index = 0; index < TAX_GOODS; index++) {
        current->trade_tons[index] = tax.traded[index];
        g_goods_name_word[index] = index % 2;
    }
    __builtin_memset(g_colonies, 0, TAX_COLONIES * sizeof g_colonies[0]);
    g_game.colony_count = tax.colony_count;
    for (colony = 0; colony < TAX_COLONIES; colony++) {
        __builtin_strcpy(g_colonies[colony].name, tax_colony_names[colony]);
        g_colonies[colony].nation = tax.colonies[colony].nation;
        g_colonies[colony].status = tax.colonies[colony].status;
        for (index = 0; index < TAX_GOODS; index++)
            g_colonies[colony].stock[index] = tax.colonies[colony].stock[index];
        g_colonies[colony].bells = tax.colonies[colony].bells;
    }
    set_up_the_music(&tax);
    generator_state = tax.generator_state;
    __builtin_memset(g_text_buf, 0, TEXT_LINE_BYTES);
}

/* Writes what raise_taxes's answer holds before popup_ask's. */
static void write_the_tax_case(void)
{
    Nation *current = g_cur_nation_rec;
    int index;
    int colony;
    u32 state;

    write_exactly(&current->tax, 1);
    write_i16(current->boycott);
    for (colony = 0; colony < TAX_COLONIES; colony++) {
        for (index = 0; index < TAX_GOODS; index++)
            write_i16(g_colonies[colony].stock[index]);
        write_exactly(&g_colonies[colony].bells, 4);
    }
    write_the_music();
    state = (u32)generator_state;
    write_exactly(&state, 4);
    write_exactly(g_text_buf, TEXT_LINE_BYTES);
}

static int taxes_changed(void *name, int change, void *typed, int flags)
{
    struct tax_case tax;

    (void)typed;
    (void)flags;
    if (!read_exactly(&tax, sizeof tax))
        exit(1);
    set_up_the_tax_case(&tax);
    raise_taxes(name, change);
    write_the_tax_case();
    return 0;
}

static void run_raise_taxes_cases(void) { run_popup_ask_cases(taxes_changed); }

/* intervention
 * Run as popup_ask's runner runs its routines, the case's text, letters and flags unused.
 * The case goes on with raise_taxes's own case and then the intervention's:
 * case:   the player's nation, the intervening nation, the mother country and the game's
 *         flags (16-bit each); each colony's population (one byte each). The texts FRIEND
 *         and INTERVENTION are among START_TEXTS; each power's adjective is the second of
 *         SEARCH_POOL's texts for an even number and the first for an odd one.
 * answer: before popup_ask's answer, what raise_taxes writes, then the game's flags
 *         (16-bit). */
extern void intervention(void);

struct intervention_case {
    i16 player_nation;
    i16 intervention_nation;
    i16 mother_country;
    i16 game_flags;
    signed char populations[TAX_COLONIES];
} __attribute__((packed));

static int intervention_declared(void *name, int chosen, void *typed, int flags)
{
    struct tax_case tax;
    struct intervention_case declared;
    int nation;
    int colony;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)flags;
    if (!read_exactly(&tax, sizeof tax) || !read_exactly(&declared, sizeof declared))
        exit(1);
    set_up_the_tax_case(&tax);
    for (nation = 0; nation < 4; nation++)
        g_nation_adjective[nation] = (nation + 1) % 2;
    for (colony = 0; colony < TAX_COLONIES; colony++)
        g_colonies[colony].pop = declared.populations[colony];
    g_game.player_nation = declared.player_nation;
    g_game.intervention_nation = declared.intervention_nation;
    g_game.mother_country_idx = declared.mother_country;
    g_game.game_flags = declared.game_flags;
    intervention();
    write_the_tax_case();
    write_i16(g_game.game_flags);
    return 0;
}

static void run_intervention_cases(void) { run_popup_ask_cases(intervention_declared); }

/* king_adjust_tax
 * Run as popup_ask's runner runs its routines, the case's text, letters and flags unused.
 * The case goes on with raise_taxes's own case and then the crown's:
 * case:   the turn counter (16-bit), the level of difficulty and the current power's tax
 *         (one byte each), the tax laid over the tax case's.
 * answer: before popup_ask's answer, what raise_taxes writes. */
extern void king_adjust_tax(void);

struct king_tax_case {
    i16 turn_counter;
    unsigned char difficulty;
    signed char tax;
} __attribute__((packed));

static int tax_adjusted(void *name, int chosen, void *typed, int flags)
{
    struct tax_case tax;
    struct king_tax_case king;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)flags;
    if (!read_exactly(&tax, sizeof tax) || !read_exactly(&king, sizeof king))
        exit(1);
    set_up_the_tax_case(&tax);
    g_game.turn_counter = king.turn_counter;
    g_game.difficulty = king.difficulty;
    g_cur_nation_rec->tax = king.tax;
    king_adjust_tax();
    write_the_tax_case();
    return 0;
}

static void run_king_adjust_tax_cases(void) { run_popup_ask_cases(tax_adjusted); }

/* europe_new_taxes
 * Run as popup_ask's runner runs its routines, the case's text, letters and flags unused.
 * The case goes on with raise_taxes's own case and then the demand's:
 * case:   the turn counter, the year and the rebels' share (16-bit each); the level of
 *         difficulty, the king's weddings, his last enemy and the current power's tax (one
 *         byte each, the tax laid over the tax case's); the power's gold (32-bit); each
 *         power's colony count and colonists (one byte each). The text pool holds
 *         SEARCH_POOL's texts; level L is named by text L % 2. Each power's leader and
 *         country are DEMANDING_LEADERS's and DEMANDING_COUNTRIES's.
 * answer: before popup_ask's answer, what raise_taxes writes, then the power's last change
 *         of tax (16-bit), the king's weddings and his last enemy (one byte each) and the
 *         routine's result (16-bit). */
extern int europe_new_taxes(void);

static const char *const demanding_leaders[4] = {
    "Stuyvesant", "", "Ab", "Twenty-three letters ok",
};
static const char *const demanding_countries[4] = {
    "New Holland", "Twenty-three letters ok", "", "Vinland",
};

struct demand_case {
    i16 turn_counter;
    i16 year;
    i16 rebel_sentiment;
    unsigned char difficulty;
    signed char marriages;
    signed char enemy;
    signed char tax;
    i32 gold;
    unsigned char colony_counts[4];
    unsigned char populations[4];
} __attribute__((packed));

static int taxes_demanded(void *name, int chosen, void *typed, int flags)
{
    struct tax_case tax;
    struct demand_case demand;
    int index;
    i16 result;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)flags;
    if (!read_exactly(&tax, sizeof tax) || !read_exactly(&demand, sizeof demand))
        exit(1);
    set_up_the_tax_case(&tax);
    for (index = 0; index < 5; index++)
        g_difficulty_words[index] = (i16)(index % 2);
    for (index = 0; index < 4; index++) {
        __builtin_memset(g_nation_text[index].leader, 0, sizeof g_nation_text[index].leader);
        __builtin_memset(g_nation_text[index].country, 0, sizeof g_nation_text[index].country);
        __builtin_strcpy(g_nation_text[index].leader, demanding_leaders[index]);
        __builtin_strcpy(g_nation_text[index].country, demanding_countries[index]);
    }
    __builtin_memcpy(g_nation_colony_count, demand.colony_counts, 4);
    __builtin_memcpy(g_nation_population, demand.populations, 4);
    g_game.turn_counter = demand.turn_counter;
    g_game.year = demand.year;
    g_game.rebel_sentiment = demand.rebel_sentiment;
    g_game.difficulty = demand.difficulty;
    g_game.year_hi = demand.marriages;
    g_game.year_lo = demand.enemy;
    g_cur_nation_rec->tax = demand.tax;
    g_cur_nation_rec->gold = demand.gold;
    g_cur_nation_rec->last_tax_delta = 0x5a5a;
    result = (i16)europe_new_taxes();
    write_the_tax_case();
    write_i16(g_cur_nation_rec->last_tax_delta);
    write_exactly(&g_game.year_hi, 1);
    write_exactly(&g_game.year_lo, 1);
    write_i16(result);
    return 0;
}

static void run_europe_new_taxes_cases(void) { run_popup_ask_cases(taxes_demanded); }

/* king_welcome
 * Run as popup_ask's runner runs its routines, the case's text, letters and flags unused.
 * case:   the level of difficulty (one byte) and the current power (16-bit). The text pool
 *         holds SEARCH_POOL's texts; level L is named by text L % 3, the third beyond those
 *         the pool counts. Each power's leader is WELCOMED_LEADERS's.
 * answer: popup_ask's. */
extern void king_welcome(void);

static const char *const welcomed_leaders[4] = {
    "Stuyvesant", "", "Ab", "Twenty-three letters ok",
};

struct welcome_case {
    unsigned char difficulty;
    i16 nation;
} __attribute__((packed));

static int king_welcomed(void *name, int chosen, void *typed, int flags)
{
    struct welcome_case welcome;
    int index;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)flags;
    if (!read_exactly(&welcome, sizeof welcome))
        exit(1);
    serve_the_search_pool();
    for (index = 0; index < 5; index++)
        g_difficulty_words[index] = (i16)(index % 3);
    for (index = 0; index < 4; index++) {
        __builtin_memset(&g_nation_text[index], 0, sizeof g_nation_text[index]);
        __builtin_strcpy(g_nation_text[index].leader, welcomed_leaders[index]);
    }
    g_game.difficulty = welcome.difficulty;
    g_cur_nation = welcome.nation;
    king_welcome();
    return 0;
}

static void run_king_welcome_cases(void) { run_popup_ask_cases(king_welcomed); }

/* royal_edicts
 * Run as popup_ask's runner runs its routines, the power given as the case's letters, the
 * text and flags unused. The case goes on with the edict's own case:
 * case:   the game's flags (16-bit); its difficulty (one byte); the year, each count of the
 *         expeditionary force and the mother country (16-bit each); each power's control
 *         byte (one byte each), war chest (32-bit each), the count at +0xe (16-bit each) and
 *         free colonists (one byte each). The text pool holds SEARCH_POOL's texts; unit
 *         kind k is named by text k % 3.
 * answer: before popup_ask's answer, each count of the force (16-bit each); each power's war
 *         chest (32-bit) and count at +0xe (16-bit). */
#define EDICT_UNIT_KINDS 24
#define EDICT_UNIT_NAMES 3

extern void royal_edicts(int nation);

struct edict_case {
    i16 game_flags;
    unsigned char difficulty;
    i16 year;
    i16 forces[4];
    i16 mother_country;
    signed char controls[4];
    i32 war_chests[4];
    i16 bells_totals[4];
    unsigned char free_colonists[4];
} __attribute__((packed));

static int edicts_given(void *name, int nation, void *typed, int flags)
{
    struct edict_case edict;
    int index;

    (void)name;
    (void)typed;
    (void)flags;
    if (!read_exactly(&edict, sizeof edict))
        exit(1);
    serve_the_search_pool();
    g_game.game_flags = edict.game_flags;
    g_game.difficulty = edict.difficulty;
    g_game.year = edict.year;
    g_game.mother_country_idx = edict.mother_country;
    __builtin_memset(g_nations, 0, 4 * sizeof g_nations[0]);
    for (index = 0; index < 4; index++) {
        g_game.royal_forces[index] = edict.forces[index];
        g_nation_text[index].control = edict.controls[index];
        g_nations[index].royal_gold = edict.war_chests[index];
        g_nations[index].bells_total = edict.bells_totals[index];
        g_nation_free_colonists[index] = edict.free_colonists[index];
    }
    for (index = 0; index < EDICT_UNIT_KINDS; index++)
        g_unit_types[index].name = index % EDICT_UNIT_NAMES;
    royal_edicts(nation);
    for (index = 0; index < 4; index++)
        write_i16(g_game.royal_forces[index]);
    for (index = 0; index < 4; index++) {
        write_exactly(&g_nations[index].royal_gold, 4);
        write_i16(g_nations[index].bells_total);
    }
    return 0;
}

static void run_royal_edicts_cases(void) { run_popup_ask_cases(edicts_given); }

/* route_get
 * Run as popup_ask's runner runs its routines, the text asked with given as the case's
 * text, the route chosen to begin with as its letters and the kind of route as its flags.
 * The case goes on with the routes' own case:
 * case:   how many routes the game counts (16-bit); whether each route goes by sea (one
 *         byte each). Route N is named PICKED_ROUTE_NAMES[N], and each route label is the
 *         first of SEARCH_POOL's texts for an even number and the second for an odd one.
 * answer: before popup_ask's answer, the current route and where its record starts within
 *         the table of routes (16-bit each). */
#define PICKED_ROUTES 4
#define ROUTE_LABELS 7

static const char *const picked_route_names[PICKED_ROUTES] = {
    "Sugar run", "", "Furs to Boston", "A route named thirty-one long..",
};

struct route_case {
    i16 route_count;
    unsigned char by_sea[PICKED_ROUTES];
} __attribute__((packed));

/* Reads the routes' case and sets the routes up as it gives them. */
static void read_and_set_up_the_routes(void)
{
    struct route_case routes;
    int index;

    if (!read_exactly(&routes, sizeof routes))
        exit(1);
    serve_the_search_pool();
    __builtin_memset(g_routes, 0, PICKED_ROUTES * sizeof g_routes[0]);
    g_game.trade_route_count = routes.route_count;
    for (index = 0; index < PICKED_ROUTES; index++) {
        __builtin_strcpy(g_routes[index].name, picked_route_names[index]);
        g_routes[index].sea = routes.by_sea[index];
    }
    for (index = 0; index < ROUTE_LABELS; index++)
        g_route_label[index] = index % 2;
    g_cur_route = 0;
    g_cur_route_rec = &g_routes[0];
}

static int route_picked(void *name, int route, void *typed, int kind)
{
    int picked;

    (void)typed;
    read_and_set_up_the_routes();
    picked = route_get(kind, route, name);
    write_i16(g_cur_route);
    write_i16((i16)((char *)g_cur_route_rec - (char *)g_routes));
    return picked;
}

/* route_delete
 * Run as route_get's runner runs it, the case's text, letters and flags unused. The routes'
 * case goes on with the carriers':
 * case:   how many units the game counts (16-bit); for each of DELETION_UNITS units its
 *         type, its byte of route and stop and its orders; the holds of each of
 *         DELETION_UNIT_TYPES unit types (one byte each).
 * answer: before popup_ask's answer, how many routes the game counts (16-bit); every byte
 *         of the PICKED_ROUTES routes; each unit's byte of route and stop and its orders
 *         (one byte each); the current route and where its record starts within the table
 *         of routes (16-bit each). */
#define DELETION_UNITS 4
#define DELETION_UNIT_TYPES 4

extern void route_delete(void);

struct deleted_route_unit {
    unsigned char type;
    unsigned char route;
    unsigned char orders;
} __attribute__((packed));

struct route_deletion_case {
    i16 unit_count;
    struct deleted_route_unit units[DELETION_UNITS];
    unsigned char holds[DELETION_UNIT_TYPES];
} __attribute__((packed));

static int route_deleted(void *name, int chosen, void *typed, int kind)
{
    struct route_deletion_case deletion;
    int index;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    read_and_set_up_the_routes();
    if (!read_exactly(&deletion, sizeof deletion))
        exit(1);
    g_game.unit_count = deletion.unit_count;
    __builtin_memset(g_units, 0, DELETION_UNITS * sizeof g_units[0]);
    for (index = 0; index < DELETION_UNITS; index++) {
        g_units[index].type = deletion.units[index].type;
        g_units[index].spec = (char)deletion.units[index].route;
        g_units[index].orders = deletion.units[index].orders;
    }
    for (index = 0; index < DELETION_UNIT_TYPES; index++)
        g_unit_types[index].holds = deletion.holds[index];
    route_delete();
    write_i16(g_game.trade_route_count);
    write_exactly(g_routes, PICKED_ROUTES * sizeof g_routes[0]);
    for (index = 0; index < DELETION_UNITS; index++) {
        write_exactly(&g_units[index].spec, 1);
        write_exactly(&g_units[index].orders, 1);
    }
    write_i16(g_cur_route);
    write_i16((i16)((char *)g_cur_route_rec - (char *)g_routes));
    return 0;
}

static void run_route_delete_cases(void) { run_popup_ask_cases(route_deleted); }

static void run_route_get_cases(void) { run_popup_ask_cases(route_picked); }

/* choose_cargo
 * Run as popup_ask's runner runs its routines, the text asked with given as the case's
 * text. Goods G is named by the search pool's text G % CARGO_NAME_TEXTS, the last of them
 * the empty text at the pool's count.
 * answer: popup_ask's answer alone. */
#define CARGO_GOODS 16
#define CARGO_NAME_TEXTS 3

static int cargo_chosen(void *name, int number, void *typed, int kind)
{
    int goods;

    (void)number;
    (void)typed;
    (void)kind;
    serve_the_search_pool();
    for (goods = 0; goods < CARGO_GOODS; goods++)
        g_goods_name_word[goods] = (i16)(goods % CARGO_NAME_TEXTS);
    return choose_cargo(name);
}

static void run_choose_cargo_cases(void) { run_popup_ask_cases(cargo_chosen); }

/* dest_get
 * Run as popup_ask's runner runs its routines, the stop chosen to begin with given as the
 * case's letters. The first route is current and the one after it is all zeros; colony C
 * is named STOP_COLONY_NAMES[C], and each European power's home port is the search pool's
 * text N % 2.
 * case:   whether the route goes by sea and its count of stops (one byte each), the colony
 *         of each of ROUTE_STOPS stops and the nation on turn (16-bit each)
 * answer: popup_ask's answer alone. */
#define ROUTE_STOPS 4
#define STOP_COLONIES 4
#define STOP_ROUTES 2

static const char *const stop_colony_names[STOP_COLONIES] = {
    "Jamestown", "", "Plymouth", "Twenty-three letters...",
};

struct stops_case {
    unsigned char by_sea;
    unsigned char count;
    i16 colonies[ROUTE_STOPS];
    i16 turn_nation;
} __attribute__((packed));

static int stop_picked(void *name, int stop, void *typed, int kind)
{
    struct stops_case stops;
    int index;

    (void)name;
    (void)typed;
    (void)kind;
    if (!read_exactly(&stops, sizeof stops))
        exit(1);
    serve_the_search_pool();
    __builtin_memset(g_routes, 0, STOP_ROUTES * sizeof g_routes[0]);
    __builtin_memset(g_colonies, 0, STOP_COLONIES * sizeof g_colonies[0]);
    for (index = 0; index < STOP_COLONIES; index++)
        __builtin_strcpy(g_colonies[index].name, stop_colony_names[index]);
    g_routes[0].sea = stops.by_sea;
    g_routes[0].count = stops.count;
    for (index = 0; index < ROUTE_STOPS; index++)
        g_routes[0].stops[index].colony = stops.colonies[index];
    g_game.turn_nation = stops.turn_nation;
    for (index = 0; index < EUROPEAN_NATION_COUNT; index++)
        g_nation_name_word[index] = (i16)(index % 2);
    g_cur_route = 0;
    g_cur_route_rec = &g_routes[0];
    return dest_get(stop);
}

static void run_dest_get_cases(void) { run_popup_ask_cases(stop_picked); }

/* game_colony_options
 * Run as popup_ask's runner runs its routines, the colony options before given as the case's
 * letters.
 * answer: popup_ask's answer is the colony options after. */
static int colony_options_set(void *name, int options, void *typed, int kind)
{
    (void)name;
    (void)typed;
    (void)kind;
    g_game.colony_options = (i16)options;
    game_colony_options();
    return g_game.colony_options;
}

static void run_game_colony_options_cases(void) { run_popup_ask_cases(colony_options_set); }

/* game_menu_options and game_menu_debug
 * Run as game_colony_options' runner runs it, the game flags or the debugging displays
 * before given as the case's letters.
 * answer: popup_ask's answer is the game flags or the debugging displays after. */
static int game_options_set(void *name, int flags, void *typed, int kind)
{
    (void)name;
    (void)typed;
    (void)kind;
    g_game.game_flags = (i16)flags;
    game_menu_options();
    return g_game.game_flags;
}

static int debug_displays_set(void *name, int flags, void *typed, int kind)
{
    (void)name;
    (void)typed;
    (void)kind;
    g_debug_flags = flags;
    game_menu_debug();
    return g_debug_flags;
}

static void run_game_menu_options_cases(void) { run_popup_ask_cases(game_options_set); }
static void run_game_menu_debug_cases(void) { run_popup_ask_cases(debug_displays_set); }

/* game_menu_sound
 * Run as game_menu_options' runner runs it, the hint flags before given as the case's
 * letters. The case goes on with the sound's own case:
 * case:   whether tunes, the music of events and sounds are played, and whether the game's
 *         disc is noted in the drive (16-bit each).
 * answer: before popup_ask's answer, the three settings, whether the game's disc is noted
 *         in the drive and the calls made on the disc player (16-bit each); popup_ask's
 *         answer is the hint flags after. */
extern void game_menu_sound(void);

struct sound_case {
    i16 music;
    i16 event_music;
    i16 effects;
    i16 game_disc;
} __attribute__((packed));

static int sound_options_set(void *name, int flags, void *typed, int kind)
{
    struct sound_case sound;

    (void)name;
    (void)typed;
    (void)kind;
    if (!read_exactly(&sound, sizeof sound))
        exit(1);
    g_game.hint_flags = (i16)flags;
    g_sound_music = sound.music;
    g_sound_event_music = sound.event_music;
    g_sound_effects = sound.effects;
    g_cd_is_game_disc = sound.game_disc;
    player_calls_made = 0;
    game_menu_sound();
    write_i16(g_sound_music);
    write_i16(g_sound_event_music);
    write_i16(g_sound_effects);
    write_i16(g_cd_is_game_disc);
    write_i16(player_calls_made);
    return g_game.hint_flags;
}

static void run_game_menu_sound_cases(void) { run_popup_ask_cases(sound_options_set); }

/* game_menu_music
 * Run as game_menu_sound's runner runs it, the tune playing before given as the case's
 * letters. The case goes on with the music's own case:
 * case:   whether tunes are played and whether the game's disc is noted in the drive
 *         (16-bit each).
 * answer: before popup_ask's answer, the tracks played, the last of them, whether the
 *         game's disc is noted in the drive and the calls made on the disc player (16-bit
 *         each); popup_ask's answer is the tune playing after. */
extern void game_menu_music(void);

struct music_case {
    i16 music;
    i16 game_disc;
} __attribute__((packed));

static int music_picked(void *name, int flags, void *typed, int kind)
{
    struct music_case music;

    (void)name;
    (void)typed;
    (void)kind;
    if (!read_exactly(&music, sizeof music))
        exit(1);
    g_cur_track = (i16)flags;
    g_sound_music = music.music;
    g_cd_is_game_disc = music.game_disc;
    g_cd_wrong_disc = 0;
    tracks_played = 0;
    last_track_played = 0;
    player_calls_made = 0;
    game_menu_music();
    write_i16(tracks_played);
    write_i16(last_track_played);
    write_i16(g_cd_is_game_disc);
    write_i16(player_calls_made);
    return g_cur_track;
}

static void run_game_menu_music_cases(void) { run_popup_ask_cases(music_picked); }

/* get_defense
 * Run as village_anger's runner runs it, the defender given as the case's letters and the
 * attacker as its flags. The village's case goes on with the defence's own case:
 * case:   for each of VILLAGE_UNITS units, its orders, specialty, condition and cargo count
 *         (one byte each); each unit kind's defence (one byte each); how many settlements the
 *         game counts (16-bit); each settlement's flags (one byte each); each kind of
 *         terrain's defence (one byte each); each power's second byte of founding fathers
 *         (one byte each); the game's flags, the viewing power, each side's combat flags and
 *         strength, and the terrain's defence, settlement and colony last noted (16-bit
 *         each).
 * answer: before popup_ask's answer, each side's combat flags and strength, the terrain's
 *         defence, settlement and colony noted, the colony asked for, whether it is the
 *         viewing player's, and the current colony's record (16-bit each). */
#define DEFENCE_TERRAIN_KINDS 29

struct defending_unit {
    unsigned char orders;
    signed char specialty;
    unsigned char condition;
    unsigned char cargo_count;
} __attribute__((packed));

struct defence_case {
    struct defending_unit units[VILLAGE_UNITS];
    unsigned char defences[UNIT_KINDS_ARMED];
    i16 settlement_count;
    unsigned char settlement_flags[VILLAGE_SETTLEMENTS];
    unsigned char terrain_defences[DEFENCE_TERRAIN_KINDS];
    unsigned char second_fathers_bytes[4];
    i16 game_flags;
    i16 view_nation;
    i16 combat_flags[2];
    i16 strengths[2];
    i16 terrain_defence;
    i16 settlement;
    i16 colony;
} __attribute__((packed));

static void set_up_the_defence(void)
{
    struct defence_case defence;
    int index;

    set_up_the_village();
    if (!read_exactly(&defence, sizeof defence))
        exit(1);
    for (index = 0; index < VILLAGE_UNITS; index++) {
        g_units[index].orders = defence.units[index].orders;
        g_units[index].spec = defence.units[index].specialty;
        g_units[index].flags2 = defence.units[index].condition;
        g_units[index].cargo_count = defence.units[index].cargo_count;
    }
    for (index = 0; index < UNIT_KINDS_ARMED; index++)
        g_unit_types[index].defence = defence.defences[index];
    g_game.settlement_count = defence.settlement_count;
    for (index = 0; index < VILLAGE_SETTLEMENTS; index++)
        g_settlements[index].flags = defence.settlement_flags[index];
    for (index = 0; index < DEFENCE_TERRAIN_KINDS; index++)
        g_terrain_rows[index].defence = defence.terrain_defences[index];
    for (index = 0; index < 4; index++)
        g_nations[index].father_bits[1] = defence.second_fathers_bytes[index];
    g_game.game_flags = defence.game_flags;
    g_game.view_nation = defence.view_nation;
    for (index = 0; index < 2; index++) {
        g_combat_flags[index] = defence.combat_flags[index];
        g_combat_str[index] = defence.strengths[index];
    }
    g_terrain_defence = defence.terrain_defence;
    g_defence_village = defence.settlement;
    g_defence_colony = defence.colony;
    set_colony(0);
}

static void write_the_defence(void)
{
    int index;

    for (index = 0; index < 2; index++) {
        write_i16(g_combat_flags[index]);
        write_i16(g_combat_str[index]);
    }
    write_i16(g_terrain_defence);
    write_i16(g_defence_village);
    write_i16(g_defence_colony);
    write_i16(g_cur_colony_idx);
    write_i16(g_cur_colony_is_players);
    write_i16((i16)(g_cur_colony_rec - g_colonies));
}

static int defended(void *name, int defender, void *typed, int attacker)
{
    int strength;

    (void)name;
    (void)typed;
    set_up_the_defence();
    strength = get_defense(defender, attacker);
    write_the_defence();
    return strength;
}

static void run_get_defense_cases(void) { run_popup_ask_cases(defended); }

/* best_defender
 * Run as get_defense's runner runs it, the unit whose stack defends given as the case's
 * letters and the attacker as its flags, with the same case and answer. */
static int best_defender_asked(void *name, int unit, void *typed, int attacker)
{
    int best;

    (void)name;
    (void)typed;
    set_up_the_defence();
    best = best_defender(unit, attacker);
    write_the_defence();
    return best;
}

static void run_best_defender_cases(void) { run_popup_ask_cases(best_defender_asked); }

/* delete_village
 * Run as popup_ask's runner runs its routines, the settlement given as the case's letters.
 * case:   the map's width and height (16-bit each); the feature plane (REMOVAL_MAP_BYTES);
 *         how many settlements and units the game counts and the selected unit (16-bit
 *         each); every byte of REMOVAL_SETTLEMENTS settlements; for each of REMOVAL_UNITS
 *         units its column, row, owner byte and home (one byte each) and the units above
 *         and below it (16-bit each); each power's count of units (one byte each); for each
 *         tribe its count of settlements, horse herds and flags (one byte each) and horses
 *         (16-bit). The text pool holds SEARCH_POOL's texts, and a tribe's adjective is the
 *         first for an even tribe and the second for an odd one.
 * answer: before popup_ask's answer, the feature plane; how many settlements and units
 *         the game counts and the selected unit (16-bit each); every byte of the
 *         settlements and the units; each power's count of units; for each tribe its count
 *         of settlements, horse herds and flags (one byte each) and horses (16-bit); the
 *         settlement and tribe last asked for (16-bit each). */
#define REMOVAL_MAP_BYTES 64
#define REMOVAL_SETTLEMENTS 5
#define REMOVAL_UNITS 6

struct removed_unit {
    unsigned char x;
    unsigned char y;
    unsigned char owner;
    signed char home;
    i16 above;
    i16 below;
} __attribute__((packed));

struct removed_tribe {
    unsigned char settlement_count;
    signed char horse_herds;
    unsigned char flags;
    i16 horses;
} __attribute__((packed));

struct removal_case {
    i16 width;
    i16 height;
    unsigned char features[REMOVAL_MAP_BYTES];
    i16 settlement_count;
    i16 unit_count;
    i16 selected_unit;
    Settlement settlements[REMOVAL_SETTLEMENTS];
    struct removed_unit units[REMOVAL_UNITS];
    unsigned char unit_counts[4];
    struct removed_tribe tribes[TRIBE_RECORDS];
} __attribute__((packed));

static unsigned char removal_planes[4][REMOVAL_MAP_BYTES];

static void set_up_the_removal(void)
{
    struct removal_case removal;
    int index;

    if (!read_exactly(&removal, sizeof removal))
        exit(1);
    __builtin_memset(removal_planes, 0, sizeof removal_planes);
    __builtin_memcpy(removal_planes[1], removal.features, REMOVAL_MAP_BYTES);
    g_plane0 = removal_planes[0];
    g_plane1 = removal_planes[1];
    g_plane2 = removal_planes[2];
    g_plane3 = removal_planes[3];
    g_map_size.w = removal.width;
    g_map_size.h = removal.height;
    serve_the_search_pool();
    g_game.settlement_count = removal.settlement_count;
    g_game.unit_count = removal.unit_count;
    g_game.selected_unit = removal.selected_unit;
    __builtin_memcpy(g_settlements, removal.settlements, sizeof removal.settlements);
    __builtin_memset(g_units, 0, REMOVAL_UNITS * sizeof g_units[0]);
    for (index = 0; index < REMOVAL_UNITS; index++) {
        g_units[index].x = removal.units[index].x;
        g_units[index].y = removal.units[index].y;
        g_units[index].flags = removal.units[index].owner;
        g_units[index].home = removal.units[index].home;
        g_units[index].link = removal.units[index].above;
        g_units[index].link2 = removal.units[index].below;
    }
    __builtin_memcpy(g_nation_unit_count, removal.unit_counts, 4);
    __builtin_memset(g_tribes, 0, TRIBE_RECORDS * sizeof g_tribes[0]);
    for (index = 0; index < TRIBE_RECORDS; index++) {
        g_tribe_settlement_count[index] = removal.tribes[index].settlement_count;
        g_tribes[index].horse_herds = removal.tribes[index].horse_herds;
        g_tribes[index].flags = removal.tribes[index].flags;
        g_tribes[index].horses = removal.tribes[index].horses;
        g_tribe[index].adjective = (i16)(index % 2);
    }
}

/* Writes what delete_village's answer holds before popup_ask's. */
static void write_the_removal(void)
{
    int index;

    write_exactly(removal_planes[1], REMOVAL_MAP_BYTES);
    write_i16(g_game.settlement_count);
    write_i16(g_game.unit_count);
    write_i16(g_game.selected_unit);
    write_exactly(g_settlements, REMOVAL_SETTLEMENTS * sizeof g_settlements[0]);
    write_exactly(g_units, REMOVAL_UNITS * sizeof g_units[0]);
    write_exactly(g_nation_unit_count, 4);
    for (index = 0; index < TRIBE_RECORDS; index++) {
        write_exactly(&g_tribe_settlement_count[index], 1);
        write_exactly(&g_tribes[index].horse_herds, 1);
        write_exactly(&g_tribes[index].flags, 1);
        write_i16(g_tribes[index].horses);
    }
    write_i16(g_cur_settlement);
    write_i16(g_cur_tribe);
}

static int village_deleted(void *name, int settlement, void *typed, int kind)
{
    (void)name;
    (void)typed;
    (void)kind;
    set_up_the_removal();
    delete_village(settlement);
    write_the_removal();
    return 0;
}

static void run_delete_village_cases(void) { run_popup_ask_cases(village_deleted); }

/* kill_tribe
 * Run as popup_ask's runner runs its routines, the tribe given as the case's letters.
 * case:   delete_village's.
 * answer: delete_village's. */
extern void kill_tribe(int tribe);

static int tribe_killed(void *name, int tribe, void *typed, int kind)
{
    (void)name;
    (void)typed;
    (void)kind;
    set_up_the_removal();
    /* The port starts each case with none asked for; a tribe that owns no settlement
     * leaves them as they were. */
    g_cur_settlement = 0;
    g_cur_tribe = 0;
    kill_tribe(tribe);
    write_the_removal();
    return 0;
}

static void run_kill_tribe_cases(void) { run_popup_ask_cases(tribe_killed); }

/* kill_offboard
 * Run as popup_ask's runner runs its routines, the nation given as the case's letters.
 * Each kind of ship is named by the search pool's text of its kind % OFFBOARD_SHIP_NAMES.
 * case:   delete_village's, then the kind of each of its units (one byte each).
 * answer: delete_village's. */
extern void kill_offboard(int nation);

#define OFFBOARD_SHIP_NAMES 3
#define OFFBOARD_FIRST_SHIP 13
#define OFFBOARD_LAST_SHIP 18

static int offboard_killed(void *name, int nation, void *typed, int kind)
{
    unsigned char kinds[REMOVAL_UNITS];
    int index;

    (void)name;
    (void)typed;
    (void)kind;
    set_up_the_removal();
    if (!read_exactly(kinds, sizeof kinds))
        exit(1);
    for (index = OFFBOARD_FIRST_SHIP; index <= OFFBOARD_LAST_SHIP; index++)
        g_unit_types[index].name = (i16)(index % OFFBOARD_SHIP_NAMES);
    for (index = 0; index < REMOVAL_UNITS; index++)
        g_units[index].type = kinds[index];
    g_cur_settlement = 0;
    g_cur_tribe = 0;
    kill_offboard(nation);
    write_the_removal();
    return 0;
}

static void run_kill_offboard_cases(void) { run_popup_ask_cases(offboard_killed); }

/* purge_square
 * Run as kill_offboard's runner runs, the square given as the case's letters, its column in
 * the low byte.
 * case:   kill_offboard's, then the terrain plane (REMOVAL_MAP_BYTES), each power's control
 *         byte (one byte each) and the mother country (16-bit).
 * answer: delete_village's. */
extern void purge_square(unsigned char x, unsigned char y);

struct purge_case {
    unsigned char terrain[REMOVAL_MAP_BYTES];
    signed char controls[4];
    i16 mother_country;
} __attribute__((packed));

static int square_purged(void *name, int square, void *typed, int kind)
{
    unsigned char kinds[REMOVAL_UNITS];
    struct purge_case purge;
    int index;

    (void)name;
    (void)typed;
    (void)kind;
    set_up_the_removal();
    if (!read_exactly(kinds, sizeof kinds) || !read_exactly(&purge, sizeof purge))
        exit(1);
    for (index = OFFBOARD_FIRST_SHIP; index <= OFFBOARD_LAST_SHIP; index++)
        g_unit_types[index].name = (i16)(index % OFFBOARD_SHIP_NAMES);
    for (index = 0; index < REMOVAL_UNITS; index++)
        g_units[index].type = kinds[index];
    __builtin_memcpy(removal_planes[0], purge.terrain, REMOVAL_MAP_BYTES);
    for (index = 0; index < 4; index++)
        g_nation_text[index].control = purge.controls[index];
    g_game.mother_country_idx = purge.mother_country;
    g_cur_settlement = 0;
    g_cur_tribe = 0;
    purge_square((unsigned char)square, (unsigned char)(square >> 8));
    write_the_removal();
    return 0;
}

static void run_purge_square_cases(void) { run_popup_ask_cases(square_purged); }

/* try_to_improve
 * Run as popup_ask's runner runs its routines, the case's text, letters and flags unused.
 * case:   PROMOTED_UNIT's kind, specialty and owner byte (one byte each); the base and bonus
 *         chances (16-bit each); the level of difficulty (one byte); the game's flags and
 *         the player's power (16-bit each); the player's power's flags and which powers have
 *         George Washington, power p at bit p (one byte each); each power's control byte
 *         (one byte each); the generator's state (32-bit). The text pool holds SEARCH_POOL's
 *         texts; unit kind k and specialty s are named by texts k % 3 and s % 3.
 * answer: before popup_ask's answer, every byte of PROMOTED_UNIT and the generator's state. */
extern void try_to_improve(int unit, int base, int bonus);

#define PROMOTED_UNIT 1
#define PROMOTION_NAMES 3
#define PROMOTION_UNIT_KINDS 24
#define WASHINGTON_BYTE 1
#define WASHINGTON_BIT 0x08

struct promotion_case {
    unsigned char kind;
    signed char specialty;
    unsigned char owner;
    i16 base;
    i16 bonus;
    unsigned char difficulty;
    i16 game_flags;
    i16 player_nation;
    unsigned char player_flags;
    unsigned char washingtons;
    signed char controls[4];
    u32 generator_state;
} __attribute__((packed));

static int unit_promoted(void *name, int chosen, void *typed, int kind)
{
    struct promotion_case promotion;
    int index;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&promotion, sizeof promotion))
        exit(1);
    serve_the_search_pool();
    for (index = 0; index < PROMOTION_UNIT_KINDS; index++)
        g_unit_types[index].name = (i16)(index % PROMOTION_NAMES);
    for (index = 0; index < SPECIALTIES; index++)
        g_spec_recs[index].expert = (i16)(index % PROMOTION_NAMES);
    __builtin_memset(&g_units[PROMOTED_UNIT], 0, sizeof g_units[0]);
    g_units[PROMOTED_UNIT].type = promotion.kind;
    g_units[PROMOTED_UNIT].spec = promotion.specialty;
    g_units[PROMOTED_UNIT].flags = promotion.owner;
    g_game.difficulty = promotion.difficulty;
    g_game.game_flags = promotion.game_flags;
    g_game.player_nation = promotion.player_nation;
    for (index = 0; index < 4; index++) {
        g_nations[index].father_bits[WASHINGTON_BYTE] =
            (promotion.washingtons >> index & 1) ? WASHINGTON_BIT : 0;
        g_nation_text[index].control = promotion.controls[index];
    }
    g_nations[promotion.player_nation].flags = promotion.player_flags;
    generator_state = promotion.generator_state;
    try_to_improve(PROMOTED_UNIT, promotion.base, promotion.bonus);
    write_exactly(&g_units[PROMOTED_UNIT], sizeof g_units[0]);
    write_generator_state();
    return 0;
}

static void run_try_to_improve_cases(void) { run_popup_ask_cases(unit_promoted); }

/* orders_fortify
 * Run as popup_ask's runner runs its routines, the case's text, letters and flags unused.
 * case:   the feature plane, then the continent plane, of an 8 by 8 map (64 bytes each);
 *         FORTIFIED_UNIT's column, row, owner byte, kind, orders, counter and moves used
 *         (one byte each); the treaties of each power, then each tribe, with each power (four
 *         bytes each); each power's first byte of fathers (one byte each); whether sound
 *         effects are on and the turn's phase (16-bit each). FORTIFIED_UNIT is selected; kind
 *         k moves k + 1; power p's adjective is text p; independence is not declared.
 * answer: before popup_ask's answer, every byte of FORTIFIED_UNIT, the turn's phase and the
 *         calls made to the sound player (16-bit each). */
extern void orders_fortify(void);
extern GameBrains g_game_brains;

#define FORTIFY_MAP_SIDE 8
#define FORTIFY_MAP_BYTES (FORTIFY_MAP_SIDE * FORTIFY_MAP_SIDE)
#define FORTIFIED_UNIT 1
#define FORTIFY_POWERS 4
#define FORTIFY_TRIBES 8
#define FORTIFY_UNIT_KINDS 24

struct fortify_case {
    unsigned char features[FORTIFY_MAP_BYTES];
    unsigned char continents[FORTIFY_MAP_BYTES];
    unsigned char x;
    unsigned char y;
    unsigned char owner;
    unsigned char kind;
    unsigned char orders;
    unsigned char counter;
    unsigned char moves_used;
    unsigned char power_treaties[FORTIFY_POWERS][FORTIFY_POWERS];
    unsigned char tribe_treaties[FORTIFY_TRIBES][FORTIFY_POWERS];
    unsigned char first_fathers_bytes[FORTIFY_POWERS];
    i16 effects;
    i16 phase;
} __attribute__((packed));

static unsigned char fortify_planes[4][FORTIFY_MAP_BYTES];

static int unit_fortified(void *name, int chosen, void *typed, int kind)
{
    struct fortify_case fortify;
    int index;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&fortify, sizeof fortify))
        exit(1);
    __builtin_memset(fortify_planes, 0, sizeof fortify_planes);
    __builtin_memcpy(fortify_planes[1], fortify.features, FORTIFY_MAP_BYTES);
    __builtin_memcpy(fortify_planes[2], fortify.continents, FORTIFY_MAP_BYTES);
    g_plane0 = fortify_planes[0];
    g_plane1 = fortify_planes[1];
    g_plane2 = fortify_planes[2];
    g_plane3 = fortify_planes[3];
    g_map_size.w = FORTIFY_MAP_SIDE;
    g_map_size.h = FORTIFY_MAP_SIDE;
    serve_the_search_pool();
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    g_game.game_flags = 0;
    g_game.selected_unit = FORTIFIED_UNIT;
    for (index = 0; index < FORTIFY_UNIT_KINDS; index++)
        g_unit_types[index].moves = (unsigned char)(index + 1);
    __builtin_memset(&g_units[FORTIFIED_UNIT], 0, sizeof g_units[0]);
    g_units[FORTIFIED_UNIT].x = fortify.x;
    g_units[FORTIFIED_UNIT].y = fortify.y;
    g_units[FORTIFIED_UNIT].flags = fortify.owner;
    g_units[FORTIFIED_UNIT].type = fortify.kind;
    g_units[FORTIFIED_UNIT].orders = fortify.orders;
    g_units[FORTIFIED_UNIT].counter = fortify.counter;
    g_units[FORTIFIED_UNIT].moves_used = fortify.moves_used;
    for (index = 0; index < FORTIFY_POWERS; index++) {
        g_nation_adjective[index] = (i16)index;
        __builtin_memcpy(g_nations[index].rel, fortify.power_treaties[index], FORTIFY_POWERS);
        g_nations[index].father_bits[0] = fortify.first_fathers_bytes[index];
    }
    for (index = 0; index < FORTIFY_TRIBES; index++)
        __builtin_memcpy(g_tribes[index].b3a, fortify.tribe_treaties[index], FORTIFY_POWERS);
    g_sound_music = 0;
    g_sound_event_music = 0;
    g_sound_effects = fortify.effects;
    player_calls_made = 0;
    g_game_brains.phase = fortify.phase;
    orders_fortify();
    write_exactly(&g_units[FORTIFIED_UNIT], sizeof g_units[0]);
    write_i16(g_game_brains.phase);
    write_i16(player_calls_made);
    return 0;
}

static void run_orders_fortify_cases(void) { run_popup_ask_cases(unit_fortified); }

/* siege_check, siege_check_2
 * Run as popup_ask's runner runs its routines, the case's text and flags unused; for
 * siege_check_2 the item chosen is the power asked about.
 * case:   the current colony's column, row and power (one byte each); the terrain plane,
 *         the feature plane, then the continent plane, of an 8 by 8 map (64 bytes each); the
 *         units counted (16-bit); for each of SIEGE_UNITS units its column, row, owner byte,
 *         kind, condition, specialty and cargo count (one byte each) and the units above and
 *         below it (16-bit each); the attack of each kind (one byte each); the treaties of
 *         each power with each power (four bytes each); each power's second byte of fathers
 *         (one byte each). The text pool holds SEARCH_POOL's texts; power p's adjective is
 *         text p, every tribe's text ADJECTIVE_WORD; independence is not declared; both
 *         sides of a fight start with SIEGE_COMBAT_BEFORE noted.
 * answer: before popup_ask's answer, what the routine returns and what it puts in its
 *         three counts, in order, then both sides' combat flags and base strengths (16-bit
 *         each). */
extern int siege_check(int *best_out, int *own_out, int *total_out);
extern int siege_check_2(int *best_out, int *own_out, int *total_out, int nation);

#define SIEGE_MAP_SIDE 8
#define SIEGE_MAP_BYTES (SIEGE_MAP_SIDE * SIEGE_MAP_SIDE)
#define SIEGE_UNITS 12
#define SIEGE_UNIT_KINDS 24
#define SIEGE_POWERS 4
#define SIEGE_TRIBES 8
#define SIEGE_COMBAT_BEFORE 0x77
#define SIEGE_SECOND_FATHERS_BYTE 1

struct siege_unit {
    unsigned char x;
    unsigned char y;
    unsigned char owner;
    unsigned char kind;
    unsigned char condition;
    unsigned char specialty;
    unsigned char cargo_count;
    i16 above;
    i16 below;
} __attribute__((packed));

struct siege_case {
    unsigned char colony_x;
    unsigned char colony_y;
    unsigned char colony_nation;
    unsigned char terrain[SIEGE_MAP_BYTES];
    unsigned char features[SIEGE_MAP_BYTES];
    unsigned char continents[SIEGE_MAP_BYTES];
    i16 unit_count;
    struct siege_unit units[SIEGE_UNITS];
    unsigned char attacks[SIEGE_UNIT_KINDS];
    unsigned char treaties[SIEGE_POWERS][SIEGE_POWERS];
    unsigned char second_fathers_bytes[SIEGE_POWERS];
} __attribute__((packed));

static unsigned char siege_planes[4][SIEGE_MAP_BYTES];

static void set_up_the_siege(void)
{
    struct siege_case siege;
    int index;

    if (!read_exactly(&siege, sizeof siege))
        exit(1);
    __builtin_memset(siege_planes, 0, sizeof siege_planes);
    __builtin_memcpy(siege_planes[0], siege.terrain, SIEGE_MAP_BYTES);
    __builtin_memcpy(siege_planes[1], siege.features, SIEGE_MAP_BYTES);
    __builtin_memcpy(siege_planes[2], siege.continents, SIEGE_MAP_BYTES);
    g_plane0 = siege_planes[0];
    g_plane1 = siege_planes[1];
    g_plane2 = siege_planes[2];
    g_plane3 = siege_planes[3];
    g_map_size.w = SIEGE_MAP_SIDE;
    g_map_size.h = SIEGE_MAP_SIDE;
    serve_the_search_pool();
    for (index = 0; index < SIEGE_TRIBES; index++)
        g_tribe[index].adjective = ADJECTIVE_WORD;
    for (index = 0; index < SIEGE_POWERS; index++)
        g_nation_adjective[index] = (i16)index;
    g_game.game_flags = 0;
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    g_cur_colony_rec = &g_colonies[0];
    g_colonies[0].x = siege.colony_x;
    g_colonies[0].y = siege.colony_y;
    g_colonies[0].nation = siege.colony_nation;
    g_game.unit_count = siege.unit_count;
    for (index = 0; index < SIEGE_UNITS; index++) {
        __builtin_memset(&g_units[index], 0, sizeof g_units[0]);
        g_units[index].x = siege.units[index].x;
        g_units[index].y = siege.units[index].y;
        g_units[index].flags = siege.units[index].owner;
        g_units[index].type = siege.units[index].kind;
        g_units[index].flags2 = siege.units[index].condition;
        g_units[index].spec = (char)siege.units[index].specialty;
        g_units[index].cargo_count = siege.units[index].cargo_count;
        g_units[index].link = siege.units[index].above;
        g_units[index].link2 = siege.units[index].below;
    }
    for (index = 0; index < SIEGE_UNIT_KINDS; index++)
        g_unit_types[index].attack = siege.attacks[index];
    for (index = 0; index < SIEGE_POWERS; index++) {
        __builtin_memcpy(g_nations[index].rel, siege.treaties[index], SIEGE_POWERS);
        g_nations[index].father_bits[SIEGE_SECOND_FATHERS_BYTE] = siege.second_fathers_bytes[index];
    }
    for (index = 0; index < 2; index++) {
        g_combat_flags[index] = SIEGE_COMBAT_BEFORE;
        g_combat_str[index] = SIEGE_COMBAT_BEFORE;
    }
}

static void write_the_siege(int returned, int best, int own, int total)
{
    write_i16(returned);
    write_i16(best);
    write_i16(own);
    write_i16(total);
    write_i16(g_combat_flags[0]);
    write_i16(g_combat_flags[1]);
    write_i16(g_combat_str[0]);
    write_i16(g_combat_str[1]);
}

static int colony_besieged(void *name, int chosen, void *typed, int kind)
{
    int best;
    int own;
    int total;
    int returned;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_siege();
    returned = siege_check(&best, &own, &total);
    write_the_siege(returned, best, own, total);
    return 0;
}

static int power_beside_colony(void *name, int chosen, void *typed, int kind)
{
    int best;
    int own;
    int total;
    int returned;

    (void)name;
    (void)typed;
    (void)kind;
    set_up_the_siege();
    returned = siege_check_2(&best, &own, &total, chosen);
    write_the_siege(returned, best, own, total);
    return 0;
}

static void run_siege_check_cases(void) { run_popup_ask_cases(colony_besieged); }
static void run_siege_check_2_cases(void) { run_popup_ask_cases(power_beside_colony); }

/* job_change_legal
 * Run as siege_check's runner runs it, the case's letters and flags unused. The siege's case
 * goes on with the job's own:
 * case:   the current colony's population, each of its people's jobs and specialities and its
 *         building bits (one byte each); the first unit on its square (16-bit); each unit
 *         kind's job (one byte each); each speciality's school (16-bit each); the person and
 *         the job (16-bit each).
 * answer: the objection, as popup_ask's answer. */
#define JOB_PEOPLE 32
#define JOB_BUILDING_BYTES 6
#define JOB_SPECIALTIES 28

struct job_legal_case {
    signed char population;
    unsigned char jobs[JOB_PEOPLE];
    unsigned char specialties[JOB_PEOPLE];
    unsigned char buildings[JOB_BUILDING_BYTES];
    i16 first_unit;
    signed char unit_kind_jobs[SIEGE_UNIT_KINDS];
    i16 schools[JOB_SPECIALTIES];
    i16 arguments[2];
} __attribute__((packed));

static int job_objected(void *name, int chosen, void *typed, int kind)
{
    struct job_legal_case given;
    int index;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_siege();
    if (!read_exactly(&given, sizeof given))
        exit(1);
    g_colonies[0].pop = given.population;
    __builtin_memcpy(g_colonies[0].jobs, given.jobs, JOB_PEOPLE);
    __builtin_memcpy(g_colonies[0].spec, given.specialties, JOB_PEOPLE);
    __builtin_memcpy(g_colonies[0].flags, given.buildings, JOB_BUILDING_BYTES);
    g_tile_first_unit = given.first_unit;
    for (index = 0; index < SIEGE_UNIT_KINDS; index++)
        g_unit_type_class[index] = given.unit_kind_jobs[index];
    for (index = 0; index < JOB_SPECIALTIES; index++)
        g_spec_recs[index].school = given.schools[index];
    return job_change_legal(given.arguments[0], given.arguments[1]);
}

static void run_job_change_legal_cases(void) { run_popup_ask_cases(job_objected); }

/* ask_port
 * Run as popup_ask's runner runs its routines, the unit given as the case's letters and
 * the port chosen to begin with as its flags shifted left by two, above whether the unit's
 * own colony is marked (2) and whether the extra item is offered (1). The case goes on with
 * the ports' own case:
 * case:   how many colonies the game counts and the nation on turn (16-bit each); the small map's terrain and continents (one byte a
 *         square); the column, row and type of unit PORT_UNIT; each colony's column, row,
 *         nation and name (PORT_NAME_BYTES bytes). The map is PORT_MAP_COLUMNS by
 *         PORT_MAP_ROWS and its directions go round from north. Each home port and country
 *         is the first of SEARCH_POOL's texts for an even nation and the second for an odd
 *         one, the other way round for the country; "More" is the first and the extra
 *         item's label the second.
 * answer: before popup_ask's answer, the ocean square noted and the current colony (16-bit
 *         each). */
#define PORT_MAP_COLUMNS 8
#define PORT_MAP_ROWS 8
#define PORT_MAP_BYTES (PORT_MAP_COLUMNS * PORT_MAP_ROWS)
#define ASKED_PORTS 34
#define PORT_NAME_BYTES 4
#define PORT_UNIT 0
#define PORT_MORE_TITLE 6
#define PORT_EXTRA_LABEL 8

struct asked_port {
    unsigned char x;
    unsigned char y;
    unsigned char nation;
    char name[PORT_NAME_BYTES];
} __attribute__((packed));

struct port_asking_case {
    i16 colony_count;
    i16 turn_nation;
    unsigned char terrain[PORT_MAP_BYTES];
    unsigned char continents[PORT_MAP_BYTES];
    unsigned char unit_x;
    unsigned char unit_y;
    unsigned char unit_type;
    struct asked_port colonies[ASKED_PORTS];
} __attribute__((packed));

static unsigned char port_planes[4][PORT_MAP_BYTES];

static void set_up_the_ports(const struct port_asking_case *ports)
{
    int index;

    __builtin_memset(port_planes, 0, sizeof port_planes);
    __builtin_memcpy(port_planes[0], ports->terrain, PORT_MAP_BYTES);
    __builtin_memcpy(port_planes[2], ports->continents, PORT_MAP_BYTES);
    g_plane0 = port_planes[0];
    g_plane1 = port_planes[1];
    g_plane2 = port_planes[2];
    g_plane3 = port_planes[3];
    g_map_size.w = PORT_MAP_COLUMNS;
    g_map_size.h = PORT_MAP_ROWS;
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    serve_the_search_pool();
    for (index = 0; index < 4; index++) {
        g_nation_name_word[index] = (i16)(index % 2);
        g_nation_name[index] = (i16)((index + 1) % 2);
    }
    g_ctitle_word[PORT_MORE_TITLE] = 0;
    g_route_label[PORT_EXTRA_LABEL] = 1;
    __builtin_memset(g_colonies, 0, ASKED_PORTS * sizeof g_colonies[0]);
    for (index = 0; index < ASKED_PORTS; index++) {
        g_colonies[index].x = ports->colonies[index].x;
        g_colonies[index].y = ports->colonies[index].y;
        g_colonies[index].nation = ports->colonies[index].nation;
        __builtin_memcpy(g_colonies[index].name, ports->colonies[index].name, PORT_NAME_BYTES);
    }
    g_game.colony_count = ports->colony_count;
    g_game.turn_nation = ports->turn_nation;
    __builtin_memset(&g_units[PORT_UNIT], 0, sizeof g_units[0]);
    g_units[PORT_UNIT].x = ports->unit_x;
    g_units[PORT_UNIT].y = ports->unit_y;
    g_units[PORT_UNIT].type = ports->unit_type;
    g_cur_colony_rec = &g_colonies[0];
    g_ocean_x = 0;
    g_ocean_y = 0;
}

static int port_asked(void *name, int unit, void *typed, int kind)
{
    struct port_asking_case ports;
    int picked;

    (void)name;
    (void)typed;
    if (!read_exactly(&ports, sizeof ports))
        exit(1);
    set_up_the_ports(&ports);
    picked = ask_port(unit, kind >> 2, (kind >> 1) & 1, kind & 1);
    write_i16((i16)g_ocean_x);
    write_i16((i16)g_ocean_y);
    write_i16((i16)(g_cur_colony_rec - g_colonies));
    return picked;
}

static void run_ask_port_cases(void) { run_popup_ask_cases(port_asked); }

/* orders_port
 * Run as ask_port's runner runs it, the selected unit PORT_UNIT and the case's letters and
 * flags unused. The ports' case goes on with the order's own:
 * case:   the game's flags (16-bit); each power's ships on their way (one byte each); the
 *         control byte of the unit's power, nought; the unit's orders (one byte each).
 * answer: before popup_ask's answer, every byte of PORT_UNIT and each power's ships on
 *         their way, then what ask_port's runner writes. */
extern void orders_port(void);

struct port_order_case {
    i16 game_flags;
    unsigned char in_transit[4];
    signed char control;
    unsigned char orders;
} __attribute__((packed));

static int port_ordered(void *name, int chosen, void *typed, int kind)
{
    struct port_asking_case ports;
    struct port_order_case order;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&ports, sizeof ports) || !read_exactly(&order, sizeof order))
        exit(1);
    set_up_the_ports(&ports);
    g_game.game_flags = order.game_flags;
    __builtin_memcpy(g_nation_ships_in_transit, order.in_transit, 4);
    g_nation_text[0].control = order.control;
    g_units[PORT_UNIT].orders = order.orders;
    g_game.selected_unit = PORT_UNIT;
    orders_port();
    write_exactly(&g_units[PORT_UNIT], sizeof g_units[0]);
    write_exactly(g_nation_ships_in_transit, 4);
    write_i16((i16)g_ocean_x);
    write_i16((i16)g_ocean_y);
    write_i16((i16)(g_cur_colony_rec - g_colonies));
    return 0;
}

static void run_orders_port_cases(void) { run_popup_ask_cases(port_ordered); }

/* orders_overboard
 * Run as popup_ask's runner runs its routines, the selected unit OVERBOARD_UNIT and the
 * case's text and letters unused. Goods are named as for choose_cargo.
 * case:   every byte of OVERBOARD_UNIT; the search pool's text naming nothing (16-bit).
 * answer: before popup_ask's answer, every byte of OVERBOARD_UNIT, then the amount the game
 *         noted or OVERBOARD_AMOUNT_NOT_NOTED and the popup's figure (16-bit each). */
extern void orders_overboard(void);

#define OVERBOARD_UNIT 2
#define OVERBOARD_AMOUNT_NOT_NOTED 0x7a7a

struct overboard_case {
    unsigned char unit[sizeof(Unit)];
    i16 nothing_word;
} __attribute__((packed));

static int overboard_thrown(void *name, int chosen, void *typed, int kind)
{
    struct overboard_case overboard;
    int goods;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&overboard, sizeof overboard))
        exit(1);
    serve_the_search_pool();
    for (goods = 0; goods < CARGO_GOODS; goods++)
        g_goods_name_word[goods] = (i16)(goods % CARGO_NAME_TEXTS);
    g_misc_words[MISC_NOTHING] = overboard.nothing_word;
    __builtin_memcpy(&g_units[OVERBOARD_UNIT], overboard.unit, sizeof(Unit));
    g_game.selected_unit = OVERBOARD_UNIT;
    g_cargo_amount = OVERBOARD_AMOUNT_NOT_NOTED;
    orders_overboard();
    write_exactly(&g_units[OVERBOARD_UNIT], sizeof g_units[0]);
    write_i16((i16)g_cargo_amount);
    write_i16((i16)g_popup_dude);
    return 0;
}

static void run_orders_overboard_cases(void) { run_popup_ask_cases(overboard_thrown); }

/* capture_cargo
 * Run as popup_ask's runner runs its routines, the case's text, letters and flags unused.
 * case:   every byte of CAPTURE_LOSER; the number of units on the winner's square, from
 *         CAPTURE_TOP down, and which of them is the winner (16-bit each); the kind and cargo
 *         count of each (one byte each); the winner's owner byte; the holds, then the size,
 *         of each of CAPTURE_KINDS kinds (one byte each); each power's control byte; each
 *         power's worth of each kind of goods (16 bytes each); the search pool's text naming
 *         nothing (16-bit). The square's units are otherwise nought and owned by power 0.
 *         Goods are named as for choose_cargo.
 * answer: before popup_ask's answer, the slot given and whether the capture is to be
 *         announced (16-bit each), then every byte of CAPTURE_STACK units from CAPTURE_TOP. */
extern int capture_cargo(int loser, int winner);
extern int g_cargo_captured;

#define CAPTURE_TOP 0
#define CAPTURE_STACK 4
#define CAPTURE_LOSER 5
#define CAPTURE_KINDS 24
#define CAPTURE_POWERS 4
#define CAPTURE_SQUARE 3
#define CAPTURE_NOT_NOTED 0x7a7a

struct capture_case {
    unsigned char loser[sizeof(Unit)];
    i16 stack_size;
    i16 winner;
    unsigned char kinds[CAPTURE_STACK];
    unsigned char loads[CAPTURE_STACK];
    unsigned char winner_owner;
    unsigned char holds[CAPTURE_KINDS];
    unsigned char sizes[CAPTURE_KINDS];
    signed char controls[CAPTURE_POWERS];
    unsigned char goods_values[CAPTURE_POWERS][CARGO_GOODS];
    i16 nothing_word;
} __attribute__((packed));

static int cargo_captured(void *name, int chosen, void *typed, int kind)
{
    struct capture_case capture;
    int index;
    int slot;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&capture, sizeof capture))
        exit(1);
    serve_the_search_pool();
    for (index = 0; index < CARGO_GOODS; index++)
        g_goods_name_word[index] = (i16)(index % CARGO_NAME_TEXTS);
    g_misc_words[MISC_NOTHING] = capture.nothing_word;
    for (index = 0; index < CAPTURE_KINDS; index++) {
        g_unit_types[index].holds = capture.holds[index];
        g_unit_types[index].size = capture.sizes[index];
    }
    for (index = 0; index < CAPTURE_POWERS; index++)
        g_nation_text[index].control = capture.controls[index];
    __builtin_memcpy(g_goods_value, capture.goods_values, sizeof capture.goods_values);
    for (index = 0; index < CAPTURE_STACK; index++) {
        __builtin_memset(&g_units[CAPTURE_TOP + index], 0, sizeof g_units[0]);
        g_units[CAPTURE_TOP + index].x = CAPTURE_SQUARE;
        g_units[CAPTURE_TOP + index].y = CAPTURE_SQUARE;
        g_units[CAPTURE_TOP + index].type = capture.kinds[index];
        g_units[CAPTURE_TOP + index].cargo_count = capture.loads[index];
        g_units[CAPTURE_TOP + index].link = index == 0 ? -1 : CAPTURE_TOP + index - 1;
        g_units[CAPTURE_TOP + index].link2 =
            index + 1 < capture.stack_size ? CAPTURE_TOP + index + 1 : -1;
    }
    g_units[CAPTURE_TOP + capture.winner].flags = capture.winner_owner;
    __builtin_memcpy(&g_units[CAPTURE_LOSER], capture.loser, sizeof(Unit));
    g_cargo_captured = CAPTURE_NOT_NOTED;
    slot = capture_cargo(CAPTURE_LOSER, CAPTURE_TOP + capture.winner);
    write_i16((i16)slot);
    write_i16((i16)g_cargo_captured);
    write_exactly(&g_units[CAPTURE_TOP], CAPTURE_STACK * sizeof g_units[0]);
    return 0;
}

static void run_capture_cargo_cases(void) { run_popup_ask_cases(cargo_captured); }

/* special_kill
 * Run as popup_ask's runner runs its routines, the case's text, letters and flags unused.
 * case:   the terrain, feature and continent planes of an 8 by 8 map (64 bytes each); the
 *         units counted, then every byte of KILL_UNITS units; the colonies counted, then
 *         every byte of KILL_COLONIES colonies; every byte of KILL_KINDS unit kinds; the
 *         loser, the winner, whether to show and the square fought over; the game flags, the
 *         player's power, the mother country and the turn (16-bit each); the difficulty; each
 *         power's tax, start column and row and control (one byte each); each power's count
 *         of units, colonies, colonists, holds, ships and armed ships, then its tally of
 *         each of the first 19 kinds (one byte each); each tribe's muskets (one byte) and
 *         horses (16-bit); the purchase table and the resource values that follow it; each
 *         power's worth of each kind of goods; the search pool's text naming nothing; the
 *         music, event music and effects switches, the music change, the disc's tracks, the
 *         tune asked for and playing, the mood and the one before, and whether the game's
 *         or another disc is in the drive (16-bit each); the amount the game noted last and
 *         the generator's state (16 and 32-bit). Power p's adjective is text p, its country
 *         text (p + 1) % 2 and its leader KILL_LEADERS[p]; a tribe's adjective is text 0;
 *         difficulty d is named by text d % 2. No rumours are placed.
 * answer: before popup_ask's answer, what the routine gives, the units counted and the
 *         unit selected (16-bit each), every byte of KILL_UNITS units, the feature and
 *         continent planes, each power's count of units, holds and armed ships, then its
 *         tallies, each power's tax, each tribe's muskets and horses, the amount noted
 *         last and whether a capture is announced (16-bit each), the music as given, the
 *         calls made to the player, the tracks played and the last of them (16-bit each), and
 *         the generator's state. */
extern int special_kill(int loser, int winner, int show, int x, int y);
extern unsigned char g_nation_unit_count[];
extern unsigned char g_nation_population[];
extern unsigned char g_nation_cargo_capacity[];
extern unsigned char g_nation_ship_count[];
extern unsigned char g_nation_armed_ships[];
extern unsigned char g_nation_colony_count[];
extern unsigned char g_unit_tally[][19];
extern unsigned char g_resource_value[];
extern int g_cargo_amount;

#define KILL_MAP_SIDE 8
#define KILL_MAP_BYTES (KILL_MAP_SIDE * KILL_MAP_SIDE)
#define KILL_UNITS 8
#define KILL_COLONIES 4
#define KILL_KINDS 24
#define KILL_POWERS 4
#define KILL_TRIBES 8
#define KILL_TALLIED_KINDS 19
#define KILL_PURCHASE_BYTES 36
#define KILL_RESOURCES 14
#define KILL_DIFFICULTIES 5

static const char *const kill_leaders[KILL_POWERS] = {
    "Leader of the first", "Second", "", "A leader named twenty-3",
};

struct kill_tribe {
    signed char muskets;
    i16 horses;
} __attribute__((packed));

struct kill_case {
    unsigned char terrain[KILL_MAP_BYTES];
    unsigned char features[KILL_MAP_BYTES];
    unsigned char continents[KILL_MAP_BYTES];
    i16 unit_count;
    unsigned char units[KILL_UNITS][sizeof(Unit)];
    i16 colony_count;
    unsigned char colonies[KILL_COLONIES][sizeof(Colony)];
    unsigned char kinds[KILL_KINDS][sizeof(UnitType)];
    i16 loser;
    i16 winner;
    i16 show;
    i16 x;
    i16 y;
    i16 game_flags;
    i16 player_nation;
    i16 mother_country;
    i16 turn;
    unsigned char difficulty;
    signed char taxes[KILL_POWERS];
    unsigned char start_columns[KILL_POWERS];
    unsigned char start_rows[KILL_POWERS];
    signed char controls[KILL_POWERS];
    unsigned char unit_counts[KILL_POWERS];
    unsigned char colony_counts[KILL_POWERS];
    unsigned char populations[KILL_POWERS];
    unsigned char cargo_capacities[KILL_POWERS];
    unsigned char ship_counts[KILL_POWERS];
    unsigned char armed_ships[KILL_POWERS];
    unsigned char tallies[KILL_POWERS][KILL_TALLIED_KINDS];
    struct kill_tribe tribes[KILL_TRIBES];
    unsigned char purchases[KILL_PURCHASE_BYTES];
    unsigned char resource_values[KILL_RESOURCES];
    unsigned char goods_values[KILL_POWERS][CARGO_GOODS];
    i16 nothing_word;
    i16 music[11];
    i16 amount_noted;
    u32 generator_state;
} __attribute__((packed));

static unsigned char kill_planes[4][KILL_MAP_BYTES];

static void set_up_the_fight(const struct kill_case *fight)
{
    int index;

    __builtin_memset(kill_planes, 0, sizeof kill_planes);
    __builtin_memcpy(kill_planes[0], fight->terrain, KILL_MAP_BYTES);
    __builtin_memcpy(kill_planes[1], fight->features, KILL_MAP_BYTES);
    __builtin_memcpy(kill_planes[2], fight->continents, KILL_MAP_BYTES);
    g_plane0 = kill_planes[0];
    g_plane1 = kill_planes[1];
    g_plane2 = kill_planes[2];
    g_plane3 = kill_planes[3];
    g_map_size.w = KILL_MAP_SIDE;
    g_map_size.h = KILL_MAP_SIDE;
    g_scenery_seed = 0;
    serve_the_search_pool();
    for (index = 0; index < KILL_TRIBES; index++)
        g_tribe[index].adjective = ADJECTIVE_WORD;
    for (index = 0; index < KILL_POWERS; index++) {
        g_nation_adjective[index] = (i16)index;
        g_nation_name_word[index] = (i16)((index + 1) % 2);
    }
    for (index = 0; index < KILL_DIFFICULTIES; index++)
        g_difficulty_words[index] = (i16)(index % 2);
    for (index = 0; index < CARGO_GOODS; index++)
        g_goods_name_word[index] = (i16)(index % CARGO_NAME_TEXTS);
    g_misc_words[MISC_NOTHING] = fight->nothing_word;
    g_game.unit_count = fight->unit_count;
    g_game.selected_unit = 0;
    __builtin_memcpy(g_units, fight->units, sizeof fight->units);
    g_game.colony_count = fight->colony_count;
    __builtin_memcpy(g_colonies, fight->colonies, sizeof fight->colonies);
    __builtin_memcpy(g_unit_types, fight->kinds, sizeof fight->kinds);
    g_game.game_flags = fight->game_flags;
    g_game.player_nation = fight->player_nation;
    g_game.mother_country_idx = fight->mother_country;
    g_game.turn_counter = fight->turn;
    g_game.difficulty = fight->difficulty;
    for (index = 0; index < KILL_POWERS; index++) {
        g_nations[index].tax = fight->taxes[index];
        g_nations[index].start_x = fight->start_columns[index];
        g_nations[index].start_y = fight->start_rows[index];
        g_nation_text[index].control = fight->controls[index];
        __builtin_memset(g_nation_text[index].leader, 0, sizeof g_nation_text[index].leader);
        __builtin_memcpy(g_nation_text[index].leader, kill_leaders[index],
                         __builtin_strlen(kill_leaders[index]));
    }
    __builtin_memcpy(g_nation_unit_count, fight->unit_counts, KILL_POWERS);
    __builtin_memcpy(g_nation_colony_count, fight->colony_counts, KILL_POWERS);
    __builtin_memcpy(g_nation_population, fight->populations, KILL_POWERS);
    __builtin_memcpy(g_nation_cargo_capacity, fight->cargo_capacities, KILL_POWERS);
    __builtin_memcpy(g_nation_ship_count, fight->ship_counts, KILL_POWERS);
    __builtin_memcpy(g_nation_armed_ships, fight->armed_ships, KILL_POWERS);
    __builtin_memcpy(g_unit_tally, fight->tallies, sizeof fight->tallies);
    for (index = 0; index < KILL_TRIBES; index++) {
        g_tribes[index].muskets = fight->tribes[index].muskets;
        g_tribes[index].horses = fight->tribes[index].horses;
    }
    __builtin_memcpy(g_recruit, fight->purchases, KILL_PURCHASE_BYTES);
    __builtin_memcpy(g_resource_value, fight->resource_values, KILL_RESOURCES);
    __builtin_memcpy(g_goods_value, fight->goods_values, sizeof fight->goods_values);
    g_sound_music = fight->music[0];
    g_sound_event_music = fight->music[1];
    g_sound_effects = fight->music[2];
    g_music_change = fight->music[3];
    disc_tracks = fight->music[4];
    g_pending_track = fight->music[5];
    g_cur_track = fight->music[6];
    g_mood = fight->music[7];
    g_next_mood = 0;
    g_prev_group = fight->music[8];
    g_cd_is_game_disc = fight->music[9];
    g_cd_wrong_disc = fight->music[10];
    player_calls_made = 0;
    tracks_played = 0;
    last_track_played = 0;
    g_cargo_amount = fight->amount_noted;
    g_cargo_captured = CAPTURE_NOT_NOTED;
    generator_state = fight->generator_state;
}

static void write_the_fight(int given)
{
    int index;

    write_i16((i16)given);
    write_i16(g_game.unit_count);
    write_i16(g_game.selected_unit);
    write_exactly(g_units, KILL_UNITS * sizeof g_units[0]);
    write_exactly(kill_planes[1], KILL_MAP_BYTES);
    write_exactly(kill_planes[2], KILL_MAP_BYTES);
    write_exactly(g_nation_unit_count, KILL_POWERS);
    write_exactly(g_nation_cargo_capacity, KILL_POWERS);
    write_exactly(g_nation_armed_ships, KILL_POWERS);
    write_exactly(g_unit_tally, KILL_POWERS * KILL_TALLIED_KINDS);
    for (index = 0; index < KILL_POWERS; index++)
        write_exactly(&g_nations[index].tax, 1);
    for (index = 0; index < KILL_TRIBES; index++) {
        write_exactly(&g_tribes[index].muskets, 1);
        write_i16(g_tribes[index].horses);
    }
    write_i16((i16)g_cargo_amount);
    write_i16((i16)g_cargo_captured);
    write_the_music();
    write_generator_state();
}

static int unit_killed(void *name, int chosen, void *typed, int kind)
{
    struct kill_case fight;
    int given;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&fight, sizeof fight))
        exit(1);
    set_up_the_fight(&fight);
    given = special_kill(fight.loser, fight.winner, fight.show, fight.x, fight.y);
    write_the_fight(given);
    return 0;
}

static void run_special_kill_cases(void) { run_popup_ask_cases(unit_killed); }

/* special_kill_stack
 * Run as special_kill's runner runs it, the loser given being any unit of the stack beaten.
 * The routine gives nothing: the answer's first number is nought. */
extern void special_kill_stack(int u, int winner, int show, int x, int y);

static int stack_killed(void *name, int chosen, void *typed, int kind)
{
    struct kill_case fight;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&fight, sizeof fight))
        exit(1);
    set_up_the_fight(&fight);
    special_kill_stack(fight.loser, fight.winner, fight.show, fight.x, fight.y);
    write_the_fight(0);
    return 0;
}

static void run_special_kill_stack_cases(void) { run_popup_ask_cases(stack_killed); }

/* free_galleon2
 * Run as special_kill's runner runs it, the treasure train being the fight's loser and the
 * power given as the case's letters. The fight's case goes on with the treasure's own:
 * case:   each power's founding fathers (four bytes each), gold, net take and war chest
 *         (32-bit each). Power p's country is named, as its home port is, by text
 *         (p + 1) % 2.
 * answer: as special_kill's, the routine giving nothing, then each power's gold, net take
 *         and war chest (32-bit each). */
extern void free_galleon2(int u, int n);

struct treasure_case {
    unsigned char fathers[KILL_POWERS][4];
    i32 gold[KILL_POWERS];
    i32 net_take[KILL_POWERS];
    i32 royal_gold[KILL_POWERS];
} __attribute__((packed));

static int treasure_brought(void *name, int nation, void *typed, int kind)
{
    struct kill_case fight;
    struct treasure_case treasure;
    int index;

    (void)name;
    (void)typed;
    (void)kind;
    if (!read_exactly(&fight, sizeof fight) || !read_exactly(&treasure, sizeof treasure))
        exit(1);
    set_up_the_fight(&fight);
    for (index = 0; index < KILL_POWERS; index++) {
        g_nation_name[index] = (i16)((index + 1) % 2);
        __builtin_memcpy(g_nations[index].father_bits, treasure.fathers[index], 4);
        g_nations[index].gold = treasure.gold[index];
        g_nations[index].net_take = treasure.net_take[index];
        g_nations[index].royal_gold = treasure.royal_gold[index];
    }
    free_galleon2(fight.loser, nation);
    write_the_fight(0);
    for (index = 0; index < KILL_POWERS; index++) {
        write_exactly(&g_nations[index].gold, 4);
        write_exactly(&g_nations[index].net_take, 4);
        write_exactly(&g_nations[index].royal_gold, 4);
    }
    return 0;
}

static void run_free_galleon2_cases(void) { run_popup_ask_cases(treasure_brought); }

/* foreign_cargo
 * Run as popup_ask's runner runs its routines, the case's text, letters and flags unused.
 * The trading unit is unit FOREIGN_UNIT and the colony, made current, colony FOREIGN_COLONY,
 * the only one. Goods are named as for choose_cargo.
 * case:   every byte of the unit, of the colony and of the four powers' records; each
 *         power's control byte; the game flags (16-bit), the difficulty (one byte) and the
 *         intervening power (16-bit); each power's worth of each kind of goods (16 bytes
 *         each); the search pool's text naming nothing (16-bit); the generator's state.
 * answer: before popup_ask's answer, what the routine gives (16-bit), every byte of the
 *         unit, of the colony and of the four powers' records, the third number of the
 *         message (32-bit, FOREIGN_PRICE_BEFORE before the routine runs), the nation the
 *         popup is framed for and the amount noted last (16-bit each), and the generator's
 *         state. */
extern int foreign_cargo(int u);
extern void set_colony(int colony);

#define FOREIGN_UNIT 0
#define FOREIGN_COLONY 0
#define FOREIGN_POWERS 4
#define FOREIGN_PRICE_NUMBER 2
#define FOREIGN_PRICE_BEFORE 0x7a7a

struct foreign_case {
    unsigned char unit[sizeof(Unit)];
    unsigned char colony[sizeof(Colony)];
    unsigned char nations[FOREIGN_POWERS][sizeof(Nation)];
    signed char controls[FOREIGN_POWERS];
    i16 game_flags;
    unsigned char difficulty;
    i16 intervention_nation;
    unsigned char goods_values[FOREIGN_POWERS][CARGO_GOODS];
    i16 nothing_word;
    u32 generator_state;
} __attribute__((packed));

static int cargo_traded_abroad(void *name, int chosen, void *typed, int kind)
{
    struct foreign_case trade;
    int index;
    int given;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&trade, sizeof trade))
        exit(1);
    serve_the_search_pool();
    for (index = 0; index < CARGO_GOODS; index++)
        g_goods_name_word[index] = (i16)(index % CARGO_NAME_TEXTS);
    g_misc_words[MISC_NOTHING] = trade.nothing_word;
    __builtin_memcpy(&g_units[FOREIGN_UNIT], trade.unit, sizeof(Unit));
    g_game.colony_count = FOREIGN_COLONY + 1;
    __builtin_memcpy(&g_colonies[FOREIGN_COLONY], trade.colony, sizeof(Colony));
    set_colony(FOREIGN_COLONY);
    __builtin_memcpy(g_nations, trade.nations, sizeof trade.nations);
    for (index = 0; index < FOREIGN_POWERS; index++)
        g_nation_text[index].control = trade.controls[index];
    g_game.game_flags = trade.game_flags;
    g_game.difficulty = trade.difficulty;
    g_game.intervention_nation = trade.intervention_nation;
    __builtin_memcpy(g_goods_value, trade.goods_values, sizeof trade.goods_values);
    g_cargo_amount = CAPTURE_NOT_NOTED;
    g_text_args[FOREIGN_PRICE_NUMBER] = FOREIGN_PRICE_BEFORE;
    generator_state = trade.generator_state;
    given = foreign_cargo(FOREIGN_UNIT);
    write_i16((i16)given);
    write_exactly(&g_units[FOREIGN_UNIT], sizeof(Unit));
    write_exactly(&g_colonies[FOREIGN_COLONY], sizeof(Colony));
    write_exactly(g_nations, FOREIGN_POWERS * sizeof g_nations[0]);
    write_exactly(&g_text_args[FOREIGN_PRICE_NUMBER], 4);
    write_i16((i16)g_popup_nation);
    write_i16((i16)g_cargo_amount);
    write_generator_state();
    return 0;
}

static void run_foreign_cargo_cases(void) { run_popup_ask_cases(cargo_traded_abroad); }

/* explore_map_square, explore_around_square, explore_area and explore_square
 * Run as popup_ask's runner runs its routines, the case's text, letters and flags unused,
 * on a map of EXPLORE_MAP_SIDE by EXPLORE_MAP_SIDE squares. The Pacific's woodcut has been
 * called for already.
 * case:   the terrain, feature, continent and site planes (64 bytes each); the scenery
 *         seed (16-bit); every byte of EXPLORE_UNITS units, all counted; the colonies
 *         counted (16-bit), then every byte of EXPLORE_COLONIES colonies; each power's
 *         control byte and four bytes of founding fathers; the arguments: a square's
 *         column and row, a nation, the flag or the radius, whether by ship and a unit
 *         (16-bit each), each routine taking those it has.
 * answer: before popup_ask's answer, the continent and site planes, and every byte of the
 *         units and the colonies. */
extern void explore_map_square(int x, int y, int nation, int flag);
extern void explore_around_square(int x, int y, int nation, int radius, int is_ship);
extern void explore_area(int u, int radius);
extern void explore_square(int u);
extern int g_hint6_shown;

#define EXPLORE_MAP_SIDE 8
#define EXPLORE_MAP_BYTES (EXPLORE_MAP_SIDE * EXPLORE_MAP_SIDE)
#define EXPLORE_UNITS 8
#define EXPLORE_COLONIES 4
#define EXPLORE_POWERS 4
#define EXPLORE_FATHER_BITS 7
#define EXPLORE_FATHER_BYTES 4
#define EXPLORE_BUILDINGS 42

struct explore_case {
    unsigned char planes[4][EXPLORE_MAP_BYTES];
    i16 scenery_seed;
    unsigned char units[EXPLORE_UNITS][sizeof(Unit)];
    i16 colony_count;
    unsigned char colonies[EXPLORE_COLONIES][sizeof(Colony)];
    signed char controls[EXPLORE_POWERS];
    unsigned char fathers[EXPLORE_POWERS][EXPLORE_FATHER_BYTES];
    signed char greater_buildings[EXPLORE_BUILDINGS];
    i16 arguments[6];
} __attribute__((packed));

static unsigned char explore_planes[4][EXPLORE_MAP_BYTES];

static void set_up_the_exploration(struct explore_case *explored)
{
    int index;

    if (!read_exactly(explored, sizeof *explored))
        exit(1);
    __builtin_memcpy(explore_planes, explored->planes, sizeof explore_planes);
    g_plane0 = explore_planes[0];
    g_plane1 = explore_planes[1];
    g_plane2 = explore_planes[2];
    g_plane3 = explore_planes[3];
    g_map_size.w = EXPLORE_MAP_SIDE;
    g_map_size.h = EXPLORE_MAP_SIDE;
    g_scenery_seed = explored->scenery_seed;
    serve_the_search_pool();
    g_game.unit_count = EXPLORE_UNITS;
    __builtin_memcpy(g_units, explored->units, sizeof explored->units);
    g_game.colony_count = explored->colony_count;
    __builtin_memcpy(g_colonies, explored->colonies, sizeof explored->colonies);
    for (index = 0; index < EXPLORE_POWERS; index++) {
        g_nation_text[index].control = explored->controls[index];
        __builtin_memcpy((unsigned char *)&g_nations[index] + EXPLORE_FATHER_BITS,
                         explored->fathers[index], EXPLORE_FATHER_BYTES);
    }
    for (index = 0; index < EXPLORE_BUILDINGS; index++)
        g_buildings[index].next_level = explored->greater_buildings[index];
    g_hint6_shown = 1;
}

static void write_the_exploration(void)
{
    write_exactly(explore_planes[2], EXPLORE_MAP_BYTES);
    write_exactly(explore_planes[3], EXPLORE_MAP_BYTES);
    write_exactly(g_units, EXPLORE_UNITS * sizeof g_units[0]);
    write_exactly(g_colonies, EXPLORE_COLONIES * sizeof g_colonies[0]);
}

#define EXPLORE_RUNNER(routine, call)                                                       \
    static int explored_by_##routine(void *name, int chosen, void *typed, int kind)        \
    {                                                                                      \
        struct explore_case explored;                                                      \
        i16 *arguments = explored.arguments;                                               \
                                                                                           \
        (void)name;                                                                        \
        (void)chosen;                                                                      \
        (void)typed;                                                                       \
        (void)kind;                                                                        \
        set_up_the_exploration(&explored);                                                 \
        call;                                                                              \
        write_the_exploration();                                                           \
        return 0;                                                                          \
    }                                                                                      \
    static void run_##routine##_cases(void) { run_popup_ask_cases(explored_by_##routine); }

EXPLORE_RUNNER(explore_map_square,
               explore_map_square(arguments[0], arguments[1], arguments[2], arguments[3]))
EXPLORE_RUNNER(explore_around_square,
               explore_around_square(arguments[0], arguments[1], arguments[2], arguments[3],
                                     arguments[4]))
EXPLORE_RUNNER(explore_area, explore_area(arguments[5], arguments[3]))
EXPLORE_RUNNER(explore_square, explore_square(arguments[5]))

/* create_unit
 * Run on an exploration's case, read first, as explore_map_square's runner reads it. Every
 * place of the unit table past the exploration's units then holds the case's filler record.
 * The original keeps the powers' counts of colonies and of free colonists in the eight bytes
 * after their counts of units, where a tribe's unit is counted. The oracle keeps other data
 * there, so those bytes are saved, hold the case's counts while the routine runs, and are
 * put back.
 * case:   the exploration's case; the filler record; the unit count and the turn (16-bit
 *         each); each unit kind's holds (one byte each); the four powers' counts of units,
 *         of colonies and of free colonists (four bytes each); the unit kind, the nation,
 *         the column and the row asked for (16-bit each).
 * answer: the exploration's answer; the record in the place after the units, or the
 *         exploration's last or the table's last nearest it; the unit count; the twelve
 *         counts; the unit made (16-bit).
 */
extern int create_unit(int type, int nation, int x, int y);

#define CREATE_TALLY_BYTES 12
#define UNIT_TABLE_CAPACITY 301

struct create_case {
    unsigned char filler[sizeof(Unit)];
    i16 unit_count;
    i16 turn;
    unsigned char holds[24];
    unsigned char tallies[CREATE_TALLY_BYTES];
    i16 arguments[4];
} __attribute__((packed));

static unsigned char oracle_bytes_past_the_unit_counts[CREATE_TALLY_BYTES - EXPLORE_POWERS];

static void set_up_the_creation(struct create_case *created)
{
    struct explore_case explored;
    int index;

    set_up_the_exploration(&explored);
    if (!read_exactly(created, sizeof *created))
        exit(1);
    for (index = EXPLORE_UNITS; index < UNIT_TABLE_CAPACITY; index++)
        __builtin_memcpy(&g_units[index], created->filler, sizeof created->filler);
    g_game.unit_count = created->unit_count;
    g_game.turn_counter = created->turn;
    for (index = 0; index < 24; index++)
        g_unit_types[index].holds = created->holds[index];
    __builtin_memcpy(oracle_bytes_past_the_unit_counts, g_nation_unit_count + EXPLORE_POWERS,
                     sizeof oracle_bytes_past_the_unit_counts);
    __builtin_memcpy(g_nation_unit_count, created->tallies, CREATE_TALLY_BYTES);
}

static void write_the_creation(struct create_case *created, i16 made)
{
    int new_place;

    __builtin_memcpy(created->tallies, g_nation_unit_count, CREATE_TALLY_BYTES);
    __builtin_memcpy(g_nation_unit_count + EXPLORE_POWERS, oracle_bytes_past_the_unit_counts,
                     sizeof oracle_bytes_past_the_unit_counts);
    write_the_exploration();
    new_place = created->unit_count < EXPLORE_UNITS ? EXPLORE_UNITS : created->unit_count;
    if (new_place > UNIT_TABLE_CAPACITY - 1)
        new_place = UNIT_TABLE_CAPACITY - 1;
    write_exactly(&g_units[new_place], sizeof g_units[0]);
    write_exactly(&g_game.unit_count, sizeof g_game.unit_count);
    write_exactly(created->tallies, CREATE_TALLY_BYTES);
    write_exactly(&made, sizeof made);
}

static int unit_created(void *name, int chosen, void *typed, int kind)
{
    struct create_case created;
    i16 made;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_creation(&created);
    made = (i16)create_unit(created.arguments[0], created.arguments[1], created.arguments[2],
                            created.arguments[3]);
    write_the_creation(&created, made);
    return 0;
}

static void run_create_unit_cases(void) { run_popup_ask_cases(unit_created); }

/* set_job
 * Run on a created unit's case, read first, as create_unit's runner reads it, the routine's
 * answer standing for the unit made. The colony named becomes current after its
 * population, power, square and job bytes are set. The colony square's three counts start
 * as JOB_SQUARE_COUNT_BEFORE, the brains' phase as JOB_PHASE_BEFORE and the flag of a
 * colony left empty as nought. Where the routine never sets its answer (B114), a colonist
 * that could not leave or a unit that could not join, nought is written for it, as the
 * port takes it.
 * case:   the created unit's case; the colony (16-bit); its population, power, column and
 *         row (one byte each); the colony square's first unit (16-bit); the colony's job
 *         bytes (one byte each); its stocks of horses, tools and muskets (16-bit each); each
 *         unit kind's job and moves, and the unit kind of each job from the
 *         colonist's on (one byte each); the unit picked on the colony's square, the unit
 *         selected, the person and the job (16-bit each).
 * answer: the created unit's answer; the colony square's first unit, its three counts and
 *         the unit picked there, the unit selected, the brains' phase and the flag of a
 *         colony left empty (16-bit each).
 */
extern int set_job(int colonist, int job);
extern int job_transfer_type(int colonist, int job);
extern int g_abandon_flag;

#define JOB_PEOPLE 32
#define JOB_EQUIPMENT_COUNT 3
#define JOB_SQUARE_COUNT_BEFORE 7
#define JOB_PHASE_BEFORE 5
#define JOB_LEAVES_THE_COLONY 2
#define JOB_JOINS_THE_COLONY 3
#define JOB_MOST_PEOPLE 0x20
#define JOB_ANSWER_UNSET 0

/* Horses, tools and muskets. */
static const int job_equipment[JOB_EQUIPMENT_COUNT] = { 8, 14, 15 };

struct job_case {
    i16 colony;
    signed char population;
    unsigned char nation;
    unsigned char x;
    unsigned char y;
    i16 first_unit;
    unsigned char jobs[JOB_PEOPLE];
    i16 equipment_stocks[JOB_EQUIPMENT_COUNT];
    signed char unit_kind_jobs[24];
    unsigned char moves[24];
    signed char job_unit_kinds[9];
    i16 picked;
    i16 selected;
    i16 arguments[2];
} __attribute__((packed));

/* Reads a job's case after the created unit's and sets it up, as set_job's runner does. */
static void set_up_the_job(struct create_case *created, struct job_case *given)
{
    Colony *colony;
    int index;

    set_up_the_creation(created);
    if (!read_exactly(given, sizeof *given))
        exit(1);
    colony = &g_colonies[given->colony];
    colony->pop = given->population;
    colony->nation = given->nation;
    colony->x = given->x;
    colony->y = given->y;
    __builtin_memcpy(colony->jobs, given->jobs, JOB_PEOPLE);
    for (index = 0; index < JOB_EQUIPMENT_COUNT; index++)
        colony->stock[job_equipment[index]] = given->equipment_stocks[index];
    set_colony(given->colony);
    for (index = 0; index < 24; index++) {
        g_unit_type_class[index] = given->unit_kind_jobs[index];
        g_unit_types[index].moves = given->moves[index];
    }
    __builtin_memcpy(g_job_unit_type, given->job_unit_kinds, sizeof given->job_unit_kinds);
    g_tile_first_unit = given->first_unit;
    g_tile_colonists = JOB_SQUARE_COUNT_BEFORE;
    g_tile_units = JOB_SQUARE_COUNT_BEFORE;
    g_tile_noncarriers = JOB_SQUARE_COUNT_BEFORE;
    g_tile_sel = given->picked;
    g_game.selected_unit = given->selected;
    g_game_brains.phase = JOB_PHASE_BEFORE;
    g_abandon_flag = 0;
}

/* Writes what set_job's runner writes, `answer` standing for the routine's. */
static void write_the_job(struct create_case *created, i16 answer)
{
    write_the_creation(created, answer);
    write_i16(g_tile_first_unit);
    write_i16(g_tile_colonists);
    write_i16(g_tile_units);
    write_i16(g_tile_noncarriers);
    write_i16(g_tile_sel);
    write_i16(g_game.selected_unit);
    write_i16(g_game_brains.phase);
    write_i16(g_abandon_flag);
}

/* Whether set_job leaves its answer unset (B114) for a move asked of it now. */
struct unset_answer_check {
    int transfer;
    int population;
    int unit_count;
};

static struct unset_answer_check note_before_the_move(int colonist, int job)
{
    struct unset_answer_check before;

    before.transfer = job_transfer_type(colonist, job);
    before.population = g_cur_colony_rec->pop;
    before.unit_count = g_game.unit_count;
    return before;
}

static int is_answer_left_unset(struct unset_answer_check before)
{
    return (before.transfer == JOB_LEAVES_THE_COLONY && g_game.unit_count == before.unit_count)
           || (before.transfer == JOB_JOINS_THE_COLONY && before.population >= JOB_MOST_PEOPLE);
}

static int job_set(void *name, int chosen, void *typed, int kind)
{
    struct create_case created;
    struct job_case given;
    struct unset_answer_check before;
    i16 answer;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_job(&created, &given);
    before = note_before_the_move(given.arguments[0], given.arguments[1]);
    answer = (i16)set_job(given.arguments[0], given.arguments[1]);
    if (is_answer_left_unset(before))
        answer = JOB_ANSWER_UNSET;
    write_the_job(&created, answer);
    return 0;
}

static void run_set_job_cases(void) { run_popup_ask_cases(job_set); }

/* try_to_set_job
 * Run as set_job's runner runs it, on its cases, with the colony screen's record a window of
 * its own, TRY_COLONY_SCREEN, the compass's and the fields' steps laid out, so that units
 * around the colony may besiege it and its people work its fields, the events' music on and
 * another disc in the drive, so that the amen is heard. Where set_job leaves its answer
 * unset (B114), the colonist of the row and the one selected, and the person brought in
 * where the routine notes one, are written as nought, as the port takes it. The job's case
 * goes on with the try's:
 * case:   each speciality's school (16-bit each); whether a square of the colony screen's map
 *         is noted, its column and row (16-bit each); the claim on each square, by column
 *         and then row (one byte each); every byte of TRY_TRIBES tribes; the settlements
 *         counted (16-bit) and every byte of TRY_SETTLEMENTS settlements; each power's gold
 *         (32-bit each) and colonies counted (one byte each); the year, the game's flags,
 *         the hint flags, the nation on turn, the settlement current and the person brought
 *         in (16-bit each); the level of difficulty and each unit kind's attack (one byte
 *         each).
 * answer: before popup_ask's answer, what set_job's runner writes, with the routine's answer
 *         in place of set_job's; the claims; every byte of the tribes; each power's gold;
 *         the hint flags, the person brought in, the colonist of the row and the one
 *         selected, whether the colony screen runs, whether a square is noted, the
 *         settlement and the tribe current, and whether the game's disc is in the drive
 *         (16-bit each). */
extern int try_to_set_job(int colonist, int job);

#define TRY_SPECIALTIES 28
#define TRY_MAP_SIDE 5
#define TRY_TRIBES 8
#define TRY_SETTLEMENTS 4
#define TRY_POWERS 4
#define TRY_UNIT_KINDS 24
#define TRY_COLONY_SCREEN 0x7c01
/* The tribe current, the colonist of the row and the one selected before the try, which
 * the case does not choose. */
#define TRY_TRIBE_BEFORE 3
#define TRY_ROW_COLONIST_BEFORE 7
#define TRY_SELECTED_COLONIST_BEFORE 9

extern void set_tribe(int tribe);
extern int get_job(int colonist);

/* The first job held outside the colony, whose holder try_to_set_job notes as brought in. */
#define TRY_FIRST_JOB_OUTSIDE 19

struct job_try_case {
    i16 schools[TRY_SPECIALTIES];
    i16 pending[3];
    signed char claims[TRY_MAP_SIDE][TRY_MAP_SIDE];
    unsigned char tribes[TRY_TRIBES][sizeof g_tribes[0]];
    i16 settlement_count;
    unsigned char settlements[TRY_SETTLEMENTS][sizeof g_settlements[0]];
    int32_t gold[TRY_POWERS];
    unsigned char colony_counts[TRY_POWERS];
    i16 year;
    i16 game_flags;
    i16 hint_flags;
    i16 turn_nation;
    i16 settlement;
    i16 person_brought_in;
    unsigned char difficulty;
    unsigned char attacks[TRY_UNIT_KINDS];
} __attribute__((packed));

static void set_up_the_try(const struct job_try_case *tried)
{
    int index;

    for (index = 0; index < TRY_SPECIALTIES; index++)
        g_spec_recs[index].school = tried->schools[index];
    g_pending_flag = tried->pending[0];
    g_pending_col = tried->pending[1];
    g_pending_row = tried->pending[2];
    __builtin_memcpy(g_tile_tribe, tried->claims, sizeof tried->claims);
    __builtin_memcpy(g_tribes, tried->tribes, sizeof tried->tribes);
    g_game.settlement_count = tried->settlement_count;
    __builtin_memcpy(g_settlements, tried->settlements, sizeof tried->settlements);
    for (index = 0; index < TRY_UNIT_KINDS; index++)
        g_unit_types[index].attack = tried->attacks[index];
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    __builtin_memcpy(g_ring_dx, ring_columns, RING_STEPS);
    __builtin_memcpy(g_ring_dy, ring_rows, RING_STEPS);
    g_sound_event_music = 1;
    g_cd_is_game_disc = 0;
    for (index = 0; index < TRY_POWERS; index++) {
        g_nations[index].gold = tried->gold[index];
        g_nation_colony_count[index] = tried->colony_counts[index];
    }
    g_game.year = tried->year;
    g_game.game_flags = tried->game_flags;
    g_game.hint_flags = tried->hint_flags;
    g_game.turn_nation = tried->turn_nation;
    g_game.difficulty = tried->difficulty;
    set_tribe(TRY_TRIBE_BEFORE);
    g_row_colonist = TRY_ROW_COLONIST_BEFORE;
    g_selected_colonist = TRY_SELECTED_COLONIST_BEFORE;
    g_cur_settlement = tried->settlement;
    g_colony_c24 = tried->person_brought_in;
    g_open_flag = 1;
    ((Screen *)&g_colony_win_rec)->win = (void *)TRY_COLONY_SCREEN;
    ((Screen *)&g_colony_win_rec)->disabled = 0;
}

static void write_the_try(void)
{
    int index;

    write_exactly(g_tile_tribe, sizeof g_tile_tribe);
    write_exactly(g_tribes, TRY_TRIBES * sizeof g_tribes[0]);
    for (index = 0; index < TRY_POWERS; index++)
        write_exactly(&g_nations[index].gold, 4);
    write_i16(g_game.hint_flags);
    write_i16(g_colony_c24);
    write_i16(g_row_colonist);
    write_i16(g_selected_colonist);
    write_i16(g_open_flag);
    write_i16(g_pending_flag);
    write_i16(g_cur_settlement);
    write_i16(g_cur_tribe);
    write_i16(g_cd_is_game_disc);
}

static int job_tried(void *name, int chosen, void *typed, int kind)
{
    struct create_case created;
    struct job_case given;
    struct job_try_case tried;
    struct unset_answer_check before;
    int colonist;
    int job;
    int old_job;
    int answer;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_job(&created, &given);
    if (!read_exactly(&tried, sizeof tried))
        exit(1);
    set_up_the_try(&tried);
    colonist = given.arguments[0];
    job = given.arguments[1];
    before = note_before_the_move(colonist, job);
    old_job = get_job(colonist);
    answer = try_to_set_job(colonist, job);
    if (answer == 0 && is_answer_left_unset(before)) {
        g_row_colonist = JOB_ANSWER_UNSET;
        g_selected_colonist = JOB_ANSWER_UNSET;
        if (old_job >= TRY_FIRST_JOB_OUTSIDE)
            g_colony_c24 = JOB_ANSWER_UNSET;
    }
    write_the_job(&created, (i16)answer);
    write_the_try();
    return 0;
}

static void run_try_to_set_job_cases(void) { run_popup_ask_cases(job_tried); }

/* check_tut
 * Run on an exploration's case, read first, as explore_map_square's runner reads it, the
 * routine's answer nought, with the compass's steps laid out and no settlements. The
 * distance last found, the square of water last found and the colony current start as
 * TUTORIAL_DISTANCE_BEFORE, TUTORIAL_OCEAN_BEFORE and TUTORIAL_COLONY_BEFORE.
 * case:   the turn, the hint flags, the tutorial flags and the unit selected (16-bit each);
 *         each power's colonies counted (one byte each); the size of each body of land
 *         (16-bit each); each terrain's food (one byte each); each power's treaty with each
 *         tribe (one byte each); each terrain's resource, and the word of each goods, power,
 *         unit kind and speciality (16-bit each).
 * answer: before popup_ask's answer, the exploration's answer; the hint flags, the tutorial
 *         flags, the distance last found, the colony current, and the column and row of the
 *         water last found (16-bit each).
 */
extern void check_tut(void);
extern void set_colony(int colony);

#define TUTORIAL_POWERS 4
#define TUTORIAL_TRIBES 8
#define TUTORIAL_REGIONS 16
#define TUTORIAL_TERRAINS 29
#define TUTORIAL_GOODS 8
#define TUTORIAL_UNIT_KINDS 24
#define TUTORIAL_SPECIALTIES 28
/* Where a power's treaty with each tribe lies in its record, after its treaties with the
 * powers. */
#define TUTORIAL_TREATIES_WITH_TRIBES_OFFSET 0x38
#define TUTORIAL_DISTANCE_BEFORE 0x63
#define TUTORIAL_OCEAN_BEFORE 0x47
#define TUTORIAL_COLONY_BEFORE 0

struct tutorial_case {
    i16 turn;
    i16 hint_flags;
    i16 tutorial_flags;
    i16 selected;
    unsigned char colony_counts[TUTORIAL_POWERS];
    i16 region_sizes[TUTORIAL_REGIONS];
    unsigned char food[TUTORIAL_TERRAINS];
    unsigned char treaties[TUTORIAL_POWERS][TUTORIAL_TRIBES];
    i16 terrain_resources[TUTORIAL_TERRAINS];
    i16 goods_words[TUTORIAL_GOODS];
    i16 nation_words[TUTORIAL_POWERS];
    i16 unit_kind_words[TUTORIAL_UNIT_KINDS];
    i16 specialty_words[TUTORIAL_SPECIALTIES];
} __attribute__((packed));

static void set_up_the_tutorial(const struct tutorial_case *taught)
{
    int index;

    g_game.turn_counter = taught->turn;
    g_game.hint_flags = taught->hint_flags;
    g_game.tutorial_flags = taught->tutorial_flags;
    g_game.selected_unit = taught->selected;
    g_game.settlement_count = 0;
    for (index = 0; index < TUTORIAL_POWERS; index++) {
        g_nation_colony_count[index] = taught->colony_counts[index];
        g_nation_name_word[index] = taught->nation_words[index];
        __builtin_memcpy((unsigned char *)&g_nations[index] + TUTORIAL_TREATIES_WITH_TRIBES_OFFSET,
                         taught->treaties[index], TUTORIAL_TRIBES);
    }
    for (index = 0; index < TUTORIAL_REGIONS; index++)
        g_region_size[index] = taught->region_sizes[index];
    for (index = 0; index < TUTORIAL_TERRAINS; index++) {
        g_terrain_rows[index].yield[0] = taught->food[index];
        g_terrain_bonus[index] = taught->terrain_resources[index];
    }
    for (index = 0; index < TUTORIAL_GOODS; index++)
        g_goods_name_word[index] = taught->goods_words[index];
    for (index = 0; index < TUTORIAL_UNIT_KINDS; index++)
        g_unit_types[index].name = taught->unit_kind_words[index];
    for (index = 0; index < TUTORIAL_SPECIALTIES; index++)
        g_spec_recs[index].name = taught->specialty_words[index];
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    g_nearest_dist = TUTORIAL_DISTANCE_BEFORE;
    g_ocean_x = TUTORIAL_OCEAN_BEFORE;
    g_ocean_y = TUTORIAL_OCEAN_BEFORE;
    set_colony(TUTORIAL_COLONY_BEFORE);
}

static int tutorial_checked(void *name, int chosen, void *typed, int kind)
{
    struct explore_case explored;
    struct tutorial_case taught;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_exploration(&explored);
    if (!read_exactly(&taught, sizeof taught))
        exit(1);
    set_up_the_tutorial(&taught);
    check_tut();
    write_the_exploration();
    write_i16(g_game.hint_flags);
    write_i16(g_game.tutorial_flags);
    write_i16((i16)g_nearest_dist);
    write_i16((i16)(g_cur_colony_rec - g_colonies));
    write_i16((i16)g_ocean_x);
    write_i16((i16)g_ocean_y);
    return 0;
}

static void run_check_tut_cases(void) { run_popup_ask_cases(tutorial_checked); }

/* colony_field_status
 * Run on an exploration's case, read first, as explore_map_square's runner reads it, the
 * routine's answer nought, with the compass's and the fields' steps laid out.
 * case:   the settlements counted (16-bit) and every byte of FIELD_STATUS_SETTLEMENTS
 *         settlements; each unit kind's attack (one byte each); the colony made current, the
 *         column and the row (16-bit each).
 * answer: before popup_ask's answer, the exploration's answer and the marks (16-bit).
 */
extern int colony_field_status(int cx, int cy);

#define FIELD_STATUS_SETTLEMENTS 4
#define FIELD_STATUS_UNIT_KINDS 24

struct field_status_case {
    i16 settlement_count;
    unsigned char settlements[FIELD_STATUS_SETTLEMENTS][sizeof g_settlements[0]];
    unsigned char attacks[FIELD_STATUS_UNIT_KINDS];
    i16 arguments[3];
} __attribute__((packed));

static int field_status_marked(void *name, int chosen, void *typed, int kind)
{
    struct explore_case explored;
    struct field_status_case given;
    int index;
    i16 marks;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_exploration(&explored);
    if (!read_exactly(&given, sizeof given))
        exit(1);
    g_game.settlement_count = given.settlement_count;
    __builtin_memcpy(g_settlements, given.settlements, sizeof given.settlements);
    for (index = 0; index < FIELD_STATUS_UNIT_KINDS; index++)
        g_unit_types[index].attack = given.attacks[index];
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    __builtin_memcpy(g_ring_dx, ring_columns, RING_STEPS);
    __builtin_memcpy(g_ring_dy, ring_rows, RING_STEPS);
    set_colony(given.arguments[0]);
    marks = (i16)colony_field_status(given.arguments[1], given.arguments[2]);
    write_the_exploration();
    write_i16(marks);
    return 0;
}

static void run_colony_field_status_cases(void) { run_popup_ask_cases(field_status_marked); }

/* colony_field_table
 * Run as colony_field_status's runner runs it, the column and the row unused. The field
 * status's case goes on with the table's own:
 * case:   whether the marks are noted as done after the colony is made current (one byte)
 *         and the marks before, by column and then row (one byte each).
 * answer: before popup_ask's answer, the exploration's answer and nought (16-bit), the
 *         marks by column and then row and whether they are noted as done (one byte each).
 */
extern void colony_field_table(void);

struct field_table_case {
    unsigned char done;
    signed char marks[5][5];
} __attribute__((packed));

static void set_up_the_field_table(void)
{
    struct explore_case explored;
    struct field_status_case given;
    struct field_table_case table;
    int index;

    set_up_the_exploration(&explored);
    if (!read_exactly(&given, sizeof given) || !read_exactly(&table, sizeof table))
        exit(1);
    g_game.settlement_count = given.settlement_count;
    __builtin_memcpy(g_settlements, given.settlements, sizeof given.settlements);
    for (index = 0; index < FIELD_STATUS_UNIT_KINDS; index++)
        g_unit_types[index].attack = given.attacks[index];
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    __builtin_memcpy(g_ring_dx, ring_columns, RING_STEPS);
    __builtin_memcpy(g_ring_dy, ring_rows, RING_STEPS);
    set_colony(given.arguments[0]);
    g_grid_marks_done = (char)table.done;
    __builtin_memcpy(g_grid_marks, table.marks, sizeof g_grid_marks);
}

static void write_the_field_table(void)
{
    write_the_exploration();
    write_i16(0);
    write_exactly(g_grid_marks, sizeof g_grid_marks);
    write_exactly(&g_grid_marks_done, 1);
}

static int field_table_marked(void *name, int chosen, void *typed, int kind)
{
    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_field_table();
    colony_field_table();
    write_the_field_table();
    return 0;
}

static void run_colony_field_table_cases(void) { run_popup_ask_cases(field_table_marked); }

/* colony_indian_table
 * Run on the field table's case, read first, as colony_field_table's runner reads it.
 * case:   each tribe's level (one byte), the treaty bytes of each European power with every
 *         nation (twelve bytes each), and both tables of claims before, by column and then
 *         row (one byte each).
 * answer: the field table's answer, then both tables of claims, by column and then row (one
 *         byte each), and the settlement, the tribe and the distance last made current or
 *         noted (16-bit each).
 */
extern void colony_indian_table(void);

#define CLAIM_TRIBES 8
#define CLAIM_POWERS 4
#define CLAIM_TREATY_BYTES 12
/* The treaty bytes start at the nation record's `rel` and run on into the padding after it. */
#define CLAIM_TREATIES_AT 0x34
#define CLAIM_TRIBE_BEFORE 0

struct claim_case {
    unsigned char levels[CLAIM_TRIBES];
    unsigned char treaties[CLAIM_POWERS][CLAIM_TREATY_BYTES];
    signed char claims[5][5];
    signed char copies[5][5];
} __attribute__((packed));

static int claims_tabled(void *name, int chosen, void *typed, int kind)
{
    struct claim_case given;
    int index;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_field_table();
    if (!read_exactly(&given, sizeof given))
        exit(1);
    for (index = 0; index < CLAIM_TRIBES; index++)
        g_tribes[index].level = given.levels[index];
    for (index = 0; index < CLAIM_POWERS; index++)
        __builtin_memcpy((unsigned char *)&g_nations[index] + CLAIM_TREATIES_AT, given.treaties[index],
                         CLAIM_TREATY_BYTES);
    __builtin_memcpy(g_tile_tribe, given.claims, sizeof g_tile_tribe);
    __builtin_memcpy(g_cell_claim, given.copies, sizeof g_cell_claim);
    set_tribe(CLAIM_TRIBE_BEFORE);
    set_village(-1);
    g_nearest_dist = 0;
    colony_indian_table();
    write_the_field_table();
    write_exactly(g_tile_tribe, sizeof g_tile_tribe);
    write_exactly(g_cell_claim, sizeof g_cell_claim);
    write_i16((i16)g_cur_settlement);
    write_i16((i16)g_cur_tribe);
    write_i16((i16)g_nearest_dist);
    return 0;
}

static void run_colony_indian_table_cases(void) { run_popup_ask_cases(claims_tabled); }

/* compute_colony_base_parameters
 * Run on preassign_colonist_to_field's case, read first, whose colonist and job wanted go
 * unused.
 * case:   whether the marks are noted as done after the colony is made current (one byte),
 *         the colonist picked (16-bit) and the carriers counted, picked and lit before
 *         (16-bit each).
 * answer: what preassign_colonist_to_field's runner writes, then the marks by column and then
 *         row and whether they are noted as done (one byte each), and the colonist picked and
 *         the carriers counted, picked and lit (16-bit each).
 */
extern void compute_colony_base_parameters(void);

struct base_case {
    unsigned char done;
    i16 picked_colonist;
    i16 carriers[3];
} __attribute__((packed));

static void set_up_the_base(void)
{
    struct preassign_case given;
    struct base_case base;

    read_the_preassignment(&given);
    if (!read_exactly(&base, sizeof base))
        exit(1);
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    g_grid_marks_done = (char)base.done;
    g_selected_colonist = base.picked_colonist;
    g_carrier_count = base.carriers[0];
    g_selected_carrier = base.carriers[1];
    g_carrier_highlight = base.carriers[2];
}

static void write_the_base(void)
{
    write_the_preassignment();
    write_exactly(g_grid_marks, sizeof g_grid_marks);
    write_exactly(&g_grid_marks_done, 1);
    write_i16((i16)g_selected_colonist);
    write_i16((i16)g_carrier_count);
    write_i16((i16)g_selected_carrier);
    write_i16((i16)g_carrier_highlight);
}

static int base_computed(void *name, int chosen, void *typed, int kind)
{
    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_base();
    compute_colony_base_parameters();
    write_the_base();
    return 0;
}

static void run_compute_colony_base_parameters_cases(void)
{
    run_popup_ask_cases(base_computed);
}

/* compute_colony_parameters
 * Run as compute_colony_base_parameters' runner runs it, on the same case, with the counts of
 * the colony's square and of the land units in Europe set to PARAMETERS_COUNT_BEFORE first.
 * answer: what compute_colony_base_parameters' runner writes, then the counts
 *         reset_colony_units' runner writes. */
#define PARAMETERS_COUNT_BEFORE 0x11

static void write_the_stack_counts(void);

extern void compute_colony_parameters(void);

static int parameters_computed(void *name, int chosen, void *typed, int kind)
{
    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_base();
    g_tile_colonists = PARAMETERS_COUNT_BEFORE;
    g_tile_units = PARAMETERS_COUNT_BEFORE;
    g_tile_noncarriers = PARAMETERS_COUNT_BEFORE;
    g_tile_first_unit = PARAMETERS_COUNT_BEFORE;
    g_tile_sel = PARAMETERS_COUNT_BEFORE;
    g_land_unit_count = PARAMETERS_COUNT_BEFORE;
    g_land_unit_index = PARAMETERS_COUNT_BEFORE;
    compute_colony_parameters();
    write_the_base();
    write_the_stack_counts();
    return 0;
}

static void run_compute_colony_parameters_cases(void)
{
    run_popup_ask_cases(parameters_computed);
}

/* ColonyWin_DrawColonyMap
 * The units are set up as for PieceDraw; then the colony and its surroundings as for
 * preassign_colonist_to_field, whose case is read next, with the compass's steps; the colony
 * screen shows the colony made current. The map's terrain is the port after the colony
 * screen's picture, on TERRAIN_SURFACE. Then come: whether counts are written over stacks,
 * the colonist chosen, whether a scout is visiting and whether the map is shown at once
 * (16-bit each); the food of the colony's own square, its goods and their amount; the
 * marks of the map's squares by column and then row; and the condition of each of the
 * village's units (one byte each).
 * answer: whether counts are written afterwards and the rolls counted */
#define TERRAIN_SURFACE 0x7e770000u

struct colony_map_case {
    i16 show_icon_counts;
    i16 picked_colonist;
    i16 scout_visit;
    i16 shown_at_once;
    unsigned char center_food;
    signed char center_goods;
    signed char center_amount;
    signed char grid_marks[COLONY_MAP_SIDE][COLONY_MAP_SIDE];
    unsigned char conditions[VILLAGE_UNITS];
} __attribute__((packed));

extern void ColonyWin_DrawColonyMap(void *window, int redraw);

/* Sets up the colony map's case and answers whether the map is shown at once. */
static int put_colony_map_case(void)
{
    struct preassign_case given;
    struct colony_map_case map;
    int number_place = colony_number_place();
    GRPort *terrain;
    int unit;

    ColonyWin_UpdateColony((void *)drawn_window, 0, 0, 0, 0);
    terrain = last_copied_from + 1;
    terrain->win = (void *)TERRAIN_SURFACE;
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    put_piece_case();
    read_the_preassignment(&given);
    if (!read_exactly(&map, sizeof map))
        exit(1);
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    *(i16 *)(drawn_window + number_place) = (i16)g_cur_colony_idx;
    g_show_icon_counts = (unsigned char)map.show_icon_counts;
    g_selected_colonist = map.picked_colonist;
    g_scout_visit = map.scout_visit;
    g_center_food = map.center_food;
    g_center_kind = map.center_goods;
    g_center_amount = map.center_amount;
    __builtin_memcpy(g_grid_marks, map.grid_marks, sizeof g_grid_marks);
    for (unit = 0; unit < VILLAGE_UNITS; unit++)
        g_units[unit].flags2 = map.conditions[unit];
    g_text_colour = SELECTION_TEXT_COLOUR;
    return map.shown_at_once;
}

static void draw_ColonyWin_DrawColonyMap(void)
{
    int shown_at_once = put_colony_map_case();

    ColonyWin_DrawColonyMap((void *)drawn_window, shown_at_once);
    drawn_result = (i16)g_draw_labels;
    second_drawn_result = (i16)g_depletion_rolls;
}
static void run_ColonyWin_DrawColonyMap_cases(void) { run_drawn_cases(draw_ColonyWin_DrawColonyMap); }

/* colony_change_mode
 * As ColonyWin_DrawColonyMap's case, on the game's colony window, whose picture is on the
 * drawn surface's picture, as for ColonyWin_DrawMiscellaneous; the building sites' grounds
 * are the program's. Then come: the window's panel number, the panel's mode and toggle and
 * the colonist on its row, as for ColonyWin_DrawColonists; what the colony's misc panel
 * shows; the handles of its buttons that buy and change what the colony builds; the window
 * port's height; the title bar's tile width and height, its title and its message timer;
 * and the first call compared (16-bit each).
 * The game is in its debug mode, so the title gives the colony's name and the date: the
 * computer's planning, which it would give otherwise, reads bytes of the colony these cases
 * do not set. The colony is named as the colony titles' cases name it, and the desktop is
 * the first of the cases' desktops, as the port's system starts with it.
 * answer: the title, weighted by place, and the colony the game was last asked for. */
struct colony_mode_case {
    i16 panel;
    i16 panel_mode;
    i16 panel_toggle;
    i16 row_colonist;
    i16 misc_mode;
    i16 building_buttons[2];
    i16 port_height;
    i16 title_tile_w;
    i16 title_tile_h;
    i16 title_choice;
    i16 message_timer;
    i16 first_call_noted;
} __attribute__((packed));

extern void colony_change_mode(void);

static void put_colony_mode_title(const struct colony_mode_case *mode)
{
    ColChild *child = (ColChild *)drawn_window;
    int index;

    ((GRPort *)drawn_window)->h = mode->port_height;
    given.desktop[0] = 0;
    given.desktop[1] = 0;
    given.desktop[2] = 640;
    given.desktop[3] = 480;
    child->tile_w = mode->title_tile_w;
    child->tile_h = mode->title_tile_h;
    __builtin_memset(child->title, 0, sizeof child->title);
    __builtin_strcpy(child->title, TITLE_BAR_TITLES[mode->title_choice]);
    child->msg_timer = mode->message_timer;
    g_season_word[0] = FIRST_SEASON_TEXT;
    g_season_word[1] = FIRST_SEASON_TEXT + 1;
    for (index = 0; index < COLONY_TITLES; index++)
        g_ctitle_word[index] = FIRST_COLONY_TITLE_TEXT + index;
    for (index = 0; index < GOODS_NAME_WORDS; index++)
        g_goods_name_word[index] = FIRST_GOODS_NAME_TEXT + index;
    g_misc_words[MISC_LOCATION] = LOCATION_TEXT;
    g_debug_mode = 1;
    __builtin_memset(g_cur_colony_rec->name, 0, sizeof g_cur_colony_rec->name);
    __builtin_strcpy(g_cur_colony_rec->name, SLOT_NAMES[g_cur_colony_idx]);
    number_pictures(&g_background_tile, 1, BACKGROUND_TILE_PICTURE);
}

/* Reads and sets up colony_change_mode's case. */
static void put_colony_mode_case(struct colony_mode_case *mode)
{
    int number_place = colony_number_place();

    if (building_button_places[1] == 0)
        find_the_building_buttons(number_place);
    put_colony_map_case();
    last_copied_from->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    if (!read_exactly(mode, sizeof *mode))
        exit(1);
    ((i16 *)drawn_window)[building_button_places[0]] = mode->building_buttons[0];
    ((i16 *)drawn_window)[building_button_places[1]] = mode->building_buttons[1];
    *(i16 *)(drawn_window + number_place - PANEL_BEFORE_COLONY) = mode->panel;
    g_panel_mode = mode->panel_mode;
    g_panel_toggle = mode->panel_toggle;
    g_row_colonist = mode->row_colonist;
    g_colony_mode = (unsigned char)mode->misc_mode;
    __builtin_memcpy(g_site_ground, program_site_grounds, sizeof program_site_grounds);
    put_colony_mode_title(mode);
}

/* Notes the calls from the case's first call compared on, while the routine runs on the
 * game's colony window, and answers the title weighted by place and the colony the game was
 * last asked for. */
static void run_noting_a_stretch_on_the_colony(int first_call, void (*routine)(void))
{
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    noting_a_stretch = 1;
    first_call_noted = first_call;
    calls_passed_over = 0;
    run_on_a_game_window(colony_screen_object, COLONY_SCREEN_BYTES, routine);
    noting_a_stretch = 0;
    drawn_result = weighted_title((ColChild *)drawn_window);
    second_drawn_result = g_cur_colony_idx;
}

static void draw_colony_change_mode(void)
{
    struct colony_mode_case mode;

    put_colony_mode_case(&mode);
    run_noting_a_stretch_on_the_colony(mode.first_call_noted, colony_change_mode);
}
static void run_colony_change_mode_cases(void) { run_drawn_cases(draw_colony_change_mode); }

/* colony_change_selected
 * As colony_change_mode's case, then the game's flags, the tutorial's flags, whether the
 * colony window takes no input and the task, counted from the routine's start, at which the
 * lesson's popup's first loop is ended, the popup being answered at the next (16-bit each). The window is the drawn
 * window's.
 * more answer: the tutorial's flags (16-bit) and whether the colony window takes no input
 * (one byte). */
struct colony_selected_case {
    i16 game_flags;
    i16 tutorial_flags;
    i16 disabled;
    i16 lesson_task;
} __attribute__((packed));

extern void colony_change_selected(void);

/* The lesson's popup is served its text, opens over the main window with no report shown
 * and no portrait, and is drawn as the popup cases draw it, in the popup font of the first
 * of the popup cases' fonts. Its first loop is ended at the task given, and it is answered
 * with its first item at the next. */
#define FIRST_POPUP_FONT_HANDLE 0x123
#define FIRST_POPUP_FONT_HEIGHT 14

static void answer_the_lesson_at(int task)
{
    __builtin_memcpy(&g_restype_text_popup, "TEXT", sizeof g_restype_text_popup);
    start_drawing_popups();
    serve_named_texts(START_TEXTS);
    __builtin_memset(&ask_given, 0, sizeof ask_given);
    ask_given.modal_tasks = task;
    ask_given.answering_task = task + 1;
    asking_round = 0;
    asking_round_started_at = 0;
    tasks_handled = 0;
    g_modal_done = 0;
    asked_dialog_part = 0;
    unlocks_asked = 0;
    heap_block_unlocks_asked = 0;
    g_popup_dude = NO_FRAME;
    g_popup_tribe = NO_FRAME;
    g_popup_nation = NO_FRAME;
    asking_a_stack_popup = 1;
    do_task_listener = answer_the_asked_popup;
    set_the_popup_tables();
    font.hfont = FIRST_POPUP_FONT_HANDLE;
    font.height = FIRST_POPUP_FONT_HEIGHT;
    g_popup_font = &font;
    g_cur_dialog = 0;
    __builtin_memset(&g_main_win, 0, sizeof g_main_win);
    ((Screen *)&g_main_win)->win = (void *)MADE_CONTROLS_OWNER;
    g_backdrop_win = 0;
    g_popup_owner = (EventWin *)&g_main_win;
    __builtin_memset(&g_report_window, 0, sizeof g_report_window);
    g_report_window.kind = -1;
    dialog_part_of(&g_report_window)->win = (void *)MAIN_REPORT_WINDOW;
    memory_by_handle[ASKED_POPUP_HEAP_HANDLE] = asked_popup_block;
    keep_radio_items_in_memory((int)(given.system_answer % MEMORY_HANDLE_COUNT));
    init_button_listener = note_button_made;
}

static void stop_answering_the_lesson(void)
{
    init_button_listener = 0;
    memory_by_handle[given.system_answer % MEMORY_HANDLE_COUNT] = 0;
    memory_by_handle[ASKED_POPUP_HEAP_HANDLE] = 0;
    asked_dialog_part = 0;
    asking_a_stack_popup = 0;
    do_task_listener = 0;
    serve_named_texts(0);
    stop_drawing_popups();
    copy_to_port_listener = note_copy_to_port;
}

static void draw_colony_change_selected(void)
{
    struct colony_mode_case mode;
    struct colony_selected_case selected;
    Screen *colony_window = (Screen *)&g_colony_win_rec;

    put_colony_mode_case(&mode);
    if (!read_exactly(&selected, sizeof selected))
        exit(1);
    g_game.game_flags = selected.game_flags;
    g_game.tutorial_flags = selected.tutorial_flags;
    colony_window->win = (void *)drawn.window;
    colony_window->disabled = (char)selected.disabled;
    answer_the_lesson_at(selected.lesson_task);
    run_noting_a_stretch_on_the_colony(mode.first_call_noted, colony_change_selected);
    stop_answering_the_lesson();
    write_i16(g_game.tutorial_flags);
    write_exactly(&colony_window->disabled, 1);
}
static void run_colony_change_selected_cases(void) { run_drawn_cases(draw_colony_change_selected); }

/* free_boycott
 * As europe_change_mode's case, the current power being the one the screen shows, as
 * set_europe makes it, its goods named by stored texts from FIRST_GOODS_NAME_TEXT on and
 * each power by FIRST_NATION_NAME_TEXT and its number; then who plays the power, the goods
 * whose boycott is lifted, the task at which the notice's first loop is ended, the notice
 * being answered at the next, and the answer (16-bit each); the power's gold and the
 * crown's war chest (32-bit each). A second popup is answered as the lesson's is.
 * answer's numbers: the title's bytes weighted by their places, and what the routine
 * gives; more answer: the power's gold and war chest (32-bit each) and the goods it
 * boycotts (16-bit). */
struct boycott_case {
    i16 control;
    i16 goods;
    i16 notice_task;
    i16 answer;
    i32 gold;
    i32 war_chest;
} __attribute__((packed));

extern int free_boycott(int good);
extern void set_europe(int n);

static int boycott_goods_given;
static int boycott_lifted;

static void lift_the_boycott_given(void)
{
    boycott_lifted = free_boycott(boycott_goods_given);
}

static void draw_free_boycott(void)
{
    struct europe_mode_case mode;
    struct boycott_case lifting;
    ColChild *child = put_europe_mode_case(&mode);
    int nation = mode.title_numbers[5];
    i32 treasury[2];
    int index;

    if (!read_exactly(&lifting, sizeof lifting))
        exit(1);
    set_europe(nation);
    for (index = 0; index < GOODS_NAME_WORDS; index++)
        g_goods_name_word[index] = (i16)(FIRST_GOODS_NAME_TEXT + index);
    for (index = 0; index < (int)(sizeof g_nation_name_word / sizeof *g_nation_name_word); index++)
        g_nation_name_word[index] = (i16)(FIRST_NATION_NAME_TEXT + index);
    g_nation_text[nation].control = (signed char)lifting.control;
    g_nations[nation].gold = lifting.gold;
    g_nations[nation].royal_gold = lifting.war_chest;
    boycott_goods_given = lifting.goods;
    answer_the_lesson_at(lifting.notice_task);
    ask_given.answers[0] = lifting.answer;
    run_noting_a_stretch_on_europe(mode.first_call_noted, lift_the_boycott_given);
    stop_answering_the_lesson();
    drawn_result = weighted_title(child);
    second_drawn_result = (i16)boycott_lifted;
    treasury[0] = (i32)g_nations[nation].gold;
    treasury[1] = (i32)g_nations[nation].royal_gold;
    write_exactly(treasury, sizeof treasury);
    write_i16(g_nations[nation].boycott);
}
static void run_free_boycott_cases(void) { run_drawn_cases(draw_free_boycott); }

/* EuropeWin_DrawInbound and EuropeWin_DrawOutBound
 * The units are set up as for PieceDraw, unit 0 and unit 1, misc words are numbered as
 * number_the_misc_words does, and each power's country is as for the crown's demands. Then
 * come: the power whose Europe the screen shows; the units there are; the column | row<<8
 * of unit 0 and of unit 1; whether the panel is shown at once; and how many more units
 * stand below units 0 and 1, each a copy of one of them and with all of them stacked one
 * below the other (none leaves the two as PieceDraw stacks them) (16-bit each). */
struct voyage_case {
    i16 nation;
    i16 unit_count;
    i16 first_place;
    i16 second_place;
    i16 shown_at_once;
    i16 fleet;
} __attribute__((packed));

extern void EuropeWin_DrawInbound(void *window, int refresh);
extern void EuropeWin_DrawOutBound(void *window, int refresh);

static void draw_a_voyage_panel(void (*draw_panel)(void *window, int refresh))
{
    struct voyage_case voyage;
    i16 *shown_nation = (i16 *)(drawn_window + PORT_SIZEOF_COLCHILD);
    int index;

    read_exactly(&voyage, sizeof voyage);
    EuropeWin_UpdateEurope((void *)drawn_window, 0, 0, 0, 0);
    last_copied_from->win = (void *)(drawn.surface ^ PICTURE_SURFACE_MARK);
    __builtin_memset(noted, 0, sizeof noted);
    calls_made = 0;
    put_piece_case();
    number_the_misc_words();
    for (index = 0; index < 4; index++) {
        __builtin_memset(g_nation_text[index].country, 0, sizeof g_nation_text[index].country);
        __builtin_strcpy(g_nation_text[index].country, demanding_countries[index]);
    }
    g_units[0].x = (unsigned char)low_byte(voyage.first_place);
    g_units[0].y = (unsigned char)high_byte(voyage.first_place);
    g_units[1].x = (unsigned char)low_byte(voyage.second_place);
    g_units[1].y = (unsigned char)high_byte(voyage.second_place);
    if (voyage.fleet != 0)
        stack_a_column_of_copies(2 + voyage.fleet);
    *shown_nation = voyage.nation;
    g_game.unit_count = voyage.unit_count;
    draw_panel((void *)drawn_window, voyage.shown_at_once);
}
static void draw_EuropeWin_DrawInbound(void) { draw_a_voyage_panel(EuropeWin_DrawInbound); }
static void run_EuropeWin_DrawInbound_cases(void) { run_drawn_cases(draw_EuropeWin_DrawInbound); }
static void draw_EuropeWin_DrawOutBound(void) { draw_a_voyage_panel(EuropeWin_DrawOutBound); }
static void run_EuropeWin_DrawOutBound_cases(void) { run_drawn_cases(draw_EuropeWin_DrawOutBound); }

/* EuropeWin_DrawTransit: as the two panels it draws. */
extern void EuropeWin_DrawTransit(void *window, int refresh);
static void draw_EuropeWin_DrawTransit(void) { draw_a_voyage_panel(EuropeWin_DrawTransit); }
static void run_EuropeWin_DrawTransit_cases(void) { run_drawn_cases(draw_EuropeWin_DrawTransit); }

/* unit_from_docks
 * Run on a created unit's case, read first, as create_unit's runner reads it, the routine's
 * answer standing for the unit made; the kind, power and square it asks for are its own.
 * case:   the created unit's case; the current power, the level of difficulty and the
 *         calling (16-bit each); the generator's state (32-bit).
 * answer: the created unit's answer; the generator's state.
 */
extern int unit_from_docks(int code);

struct docks_case {
    i16 nation;
    i16 difficulty;
    i16 calling;
    u32 generator_state;
} __attribute__((packed));

static int unit_made_on_the_docks(void *name, int chosen, void *typed, int kind)
{
    struct create_case created;
    struct docks_case docks;
    i16 made;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_creation(&created);
    if (!read_exactly(&docks, sizeof docks))
        exit(1);
    g_cur_nation = docks.nation;
    g_game.difficulty = docks.difficulty;
    generator_state = docks.generator_state;
    made = (i16)unit_from_docks(docks.calling);
    write_the_creation(&created, made);
    write_generator_state();
    return 0;
}

static void run_unit_from_docks_cases(void) { run_popup_ask_cases(unit_made_on_the_docks); }

/* negotiate_ai
 * Run as popup_ask's runner runs it, the routine's answer nought, on the fortification's
 * small map, its directions going round from north. Every body of land weighs nothing for
 * is_enemy. Power p's adjective is SEARCH_POOL's text p % 2.
 * case:   the two powers, the game's flags, the count of turns, the player's power and the
 *         strongest power (16-bit each); each power's colonists in colonies and colonists
 *         (one byte each); each power's military power (16-bit); each leader's four bytes;
 *         each power's flags and treaty with each of the four (one byte each); the feature
 *         and continent planes; the units counted (16-bit); each of NEGOTIATION_UNITS
 *         units' column, row, owner byte, kind and orders and each of FORTIFY_UNIT_KINDS
 *         kinds' attack (one byte each).
 * answer: each power's treaty with each of the four; each unit's orders.
 */
extern void negotiate_ai(int nation, int other);

#define NEGOTIATION_POWERS 4
#define NEGOTIATION_UNITS 8

struct negotiated_unit {
    unsigned char x;
    unsigned char y;
    unsigned char owner;
    unsigned char kind;
    unsigned char orders;
} __attribute__((packed));

struct negotiation_case {
    i16 nation;
    i16 other_nation;
    i16 game_flags;
    i16 turn;
    i16 player_nation;
    i16 strongest_nation;
    unsigned char colony_populations[NEGOTIATION_POWERS];
    unsigned char populations[NEGOTIATION_POWERS];
    u16 military_powers[NEGOTIATION_POWERS];
    unsigned char leader_traits[NEGOTIATION_POWERS][4];
    unsigned char flags[NEGOTIATION_POWERS];
    unsigned char treaties[NEGOTIATION_POWERS][NEGOTIATION_POWERS];
    unsigned char features[FORTIFY_MAP_BYTES];
    unsigned char continents[FORTIFY_MAP_BYTES];
    i16 unit_count;
    struct negotiated_unit units[NEGOTIATION_UNITS];
    unsigned char attacks[FORTIFY_UNIT_KINDS];
} __attribute__((packed));

static int powers_negotiated(void *name, int chosen, void *typed, int kind)
{
    struct negotiation_case negotiation;
    int index;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&negotiation, sizeof negotiation))
        exit(1);
    __builtin_memset(fortify_planes, 0, sizeof fortify_planes);
    __builtin_memcpy(fortify_planes[1], negotiation.features, FORTIFY_MAP_BYTES);
    __builtin_memcpy(fortify_planes[2], negotiation.continents, FORTIFY_MAP_BYTES);
    g_plane0 = fortify_planes[0];
    g_plane1 = fortify_planes[1];
    g_plane2 = fortify_planes[2];
    g_plane3 = fortify_planes[3];
    g_map_size.w = FORTIFY_MAP_SIDE;
    g_map_size.h = FORTIFY_MAP_SIDE;
    __builtin_memcpy(g_dir_dx, compass_columns, COMPASS_STEPS);
    __builtin_memcpy(g_dir_dy, compass_rows, COMPASS_STEPS);
    serve_the_search_pool();
    g_game.game_flags = negotiation.game_flags;
    g_game.turn_counter = negotiation.turn;
    g_game.player_nation = negotiation.player_nation;
    g_rank_ids[NEGOTIATION_POWERS - 1] = negotiation.strongest_nation;
    __builtin_memcpy(g_pop_by_nation, negotiation.colony_populations, NEGOTIATION_POWERS);
    __builtin_memcpy(g_nation_population, negotiation.populations, NEGOTIATION_POWERS);
    __builtin_memcpy(g_military_power, negotiation.military_powers,
                     sizeof negotiation.military_powers);
    __builtin_memcpy(g_leader_traits, negotiation.leader_traits, sizeof negotiation.leader_traits);
    __builtin_memset(g_region_colony_count, 0, NEGOTIATION_POWERS * sizeof g_region_colony_count[0]);
    __builtin_memset(g_region_unit_count, 0, NEGOTIATION_POWERS * sizeof g_region_unit_count[0]);
    __builtin_memset(g_region_attack, 0, NEGOTIATION_POWERS * sizeof g_region_attack[0]);
    for (index = 0; index < NEGOTIATION_POWERS; index++) {
        g_nation_adjective[index] = (i16)(index % 2);
        g_nations[index].flags = negotiation.flags[index];
        __builtin_memcpy(g_nations[index].rel, negotiation.treaties[index], NEGOTIATION_POWERS);
    }
    g_game.unit_count = negotiation.unit_count;
    __builtin_memset(g_units, 0, NEGOTIATION_UNITS * sizeof g_units[0]);
    for (index = 0; index < NEGOTIATION_UNITS; index++) {
        g_units[index].x = negotiation.units[index].x;
        g_units[index].y = negotiation.units[index].y;
        g_units[index].flags = negotiation.units[index].owner;
        g_units[index].type = negotiation.units[index].kind;
        g_units[index].orders = negotiation.units[index].orders;
    }
    for (index = 0; index < FORTIFY_UNIT_KINDS; index++)
        g_unit_types[index].attack = negotiation.attacks[index];
    negotiate_ai(negotiation.nation, negotiation.other_nation);
    for (index = 0; index < NEGOTIATION_POWERS; index++)
        write_exactly(g_nations[index].rel, NEGOTIATION_POWERS);
    for (index = 0; index < NEGOTIATION_UNITS; index++)
        write_exactly(&g_units[index].orders, 1);
    return 0;
}

static void run_negotiate_ai_cases(void) { run_popup_ask_cases(powers_negotiated); }

/* route_name
 * Run as ask_port's runner runs it, the case's letters and flags unused. The ports' case
 * goes on with the stop's own:
 * case:   the route made current (16-bit); every route's record; the stop current and the
 *         unit the route editor shows (16-bit each); the carriers' case, as route_delete's
 *         runner reads it, laid over unit PORT_UNIT.
 * answer: before popup_ask's answer, what ask_port's runner writes; every route's record;
 *         each carrier's byte of route and stop and its orders; the stop current and where
 *         its entry starts, counted from the route table (16-bit each). */
extern void route_name(void);

#define NAMING_ROUTE_RECORDS 12

struct stop_naming_case {
    i16 route;
    unsigned char routes[NAMING_ROUTE_RECORDS][sizeof g_routes[0]];
    i16 stop;
    i16 unit;
    struct route_deletion_case carriers;
} __attribute__((packed));

static void set_up_the_stop_naming(const struct stop_naming_case *naming)
{
    int index;

    __builtin_memcpy(g_routes, naming->routes, sizeof naming->routes);
    set_dest(naming->route);
    g_route_stop = naming->stop;
    g_route_unit = naming->unit;
    g_game.unit_count = naming->carriers.unit_count;
    __builtin_memset(&g_units[PORT_UNIT + 1], 0, (DELETION_UNITS - 1) * sizeof g_units[0]);
    for (index = 0; index < DELETION_UNITS; index++) {
        g_units[index].type = naming->carriers.units[index].type;
        g_units[index].spec = (char)naming->carriers.units[index].route;
        g_units[index].orders = naming->carriers.units[index].orders;
    }
    for (index = 0; index < DELETION_UNIT_TYPES; index++)
        g_unit_types[index].holds = naming->carriers.holds[index];
}

static void write_the_stop_naming(void)
{
    int index;

    write_i16((i16)g_ocean_x);
    write_i16((i16)g_ocean_y);
    write_i16((i16)(g_cur_colony_rec - g_colonies));
    write_exactly(g_routes, NAMING_ROUTE_RECORDS * sizeof g_routes[0]);
    for (index = 0; index < DELETION_UNITS; index++) {
        write_exactly(&g_units[index].spec, 1);
        write_exactly(&g_units[index].orders, 1);
    }
    write_i16((i16)g_route_stop);
    write_i16((i16)((char *)g_cur_route_stop - (char *)g_routes));
}

static int stop_named(void *name, int chosen, void *typed, int kind)
{
    struct port_asking_case ports;
    struct stop_naming_case naming;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&ports, sizeof ports) || !read_exactly(&naming, sizeof naming))
        exit(1);
    set_up_the_ports(&ports);
    set_up_the_stop_naming(&naming);
    route_name();
    write_the_stop_naming();
    return 0;
}

static void run_route_name_cases(void) { run_popup_ask_cases(stop_named); }

/* route_order
 * Run as route_name's runner runs it, the case's letters and flags unused, and the goods
 * named as for choose_cargo. The ports' case goes on with the order's own:
 * case:   the route made current and the stop made current (16-bit each); every route's
 *         record; the width of each goods' icon, whether the loading strip is clicked and
 *         the column clicked (16-bit each).
 * answer: before popup_ask's answer, what ask_port's runner writes; every route's record;
 *         the first name slot. */
extern void route_order(int side, int x, int y);
extern void set_route(int stop);

#define ORDERED_GOODS 16
#define FIRST_GOODS_ICON 23
#define ORDER_NAME_SLOT_BYTES 80

struct cargo_order_case {
    i16 route;
    i16 stop;
    unsigned char routes[NAMING_ROUTE_RECORDS][sizeof g_routes[0]];
    i16 icon_widths[ORDERED_GOODS];
    i16 is_loading;
    i16 x;
} __attribute__((packed));

static int cargo_ordered(void *name, int chosen, void *typed, int kind)
{
    struct port_asking_case ports;
    struct cargo_order_case order;
    int goods;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&ports, sizeof ports) || !read_exactly(&order, sizeof order))
        exit(1);
    set_up_the_ports(&ports);
    for (goods = 0; goods < CARGO_GOODS; goods++)
        g_goods_name_word[goods] = (i16)(goods % CARGO_NAME_TEXTS);
    __builtin_memcpy(g_routes, order.routes, sizeof order.routes);
    set_dest(order.route);
    set_route(order.stop);
    for (goods = 0; goods < ORDERED_GOODS; goods++) {
        __builtin_memset(&g_icon_sprites[FIRST_GOODS_ICON + goods], 0, sizeof g_icon_sprites[0]);
        g_icon_sprites[FIRST_GOODS_ICON + goods].area.right = order.icon_widths[goods];
    }
    __builtin_memset(g_name_slots[0], 0, ORDER_NAME_SLOT_BYTES);
    route_order(order.is_loading, order.x, 0);
    write_i16((i16)g_ocean_x);
    write_i16((i16)g_ocean_y);
    write_i16((i16)(g_cur_colony_rec - g_colonies));
    write_exactly(g_routes, sizeof order.routes);
    write_exactly(g_name_slots[0], ORDER_NAME_SLOT_BYTES);
    return 0;
}

static void run_route_order_cases(void) { run_popup_ask_cases(cargo_ordered); }

/* route_box_parse
 * Run as route_name's runner runs it, the goods named and their icons laid out as for
 * route_order's. The ports' case goes on with the click's own:
 * case:   route_name's case; the width of each goods' icon, then the column and the row
 *         clicked (16-bit each).
 * answer: before popup_ask's answer, what route_name's runner writes; the first name slot.
 */
extern void route_box_parse(int x, int y);

struct route_box_case {
    struct stop_naming_case naming;
    i16 icon_widths[ORDERED_GOODS];
    i16 x;
    i16 y;
} __attribute__((packed));

static int route_box_clicked(void *name, int chosen, void *typed, int kind)
{
    struct port_asking_case ports;
    struct route_box_case box;
    int goods;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&ports, sizeof ports) || !read_exactly(&box, sizeof box))
        exit(1);
    set_up_the_ports(&ports);
    set_up_the_stop_naming(&box.naming);
    for (goods = 0; goods < CARGO_GOODS; goods++)
        g_goods_name_word[goods] = (i16)(goods % CARGO_NAME_TEXTS);
    for (goods = 0; goods < ORDERED_GOODS; goods++) {
        __builtin_memset(&g_icon_sprites[FIRST_GOODS_ICON + goods], 0, sizeof g_icon_sprites[0]);
        g_icon_sprites[FIRST_GOODS_ICON + goods].area.right = box.icon_widths[goods];
    }
    __builtin_memset(g_name_slots[0], 0, ORDER_NAME_SLOT_BYTES);
    route_box_parse(box.x, box.y);
    write_the_stop_naming();
    write_exactly(g_name_slots[0], ORDER_NAME_SLOT_BYTES);
    return 0;
}

static void run_route_box_parse_cases(void) { run_popup_ask_cases(route_box_clicked); }

/* land_ho
 * Run as popup_ask's runner runs it, the routine's answer nought.
 * case:   the power whose turn it is and the game's flags (16-bit each); the powers' texts;
 *         the bytes of woodcuts seen.
 * answer: the powers' texts; the bytes of woodcuts seen.
 */
extern void land_ho(void);

#define LANDING_POWERS 4

struct landing_case {
    i16 turn_nation;
    i16 game_flags;
    unsigned char nation_texts[LANDING_POWERS][sizeof(NationText)];
    unsigned char woodcuts_seen[sizeof g_game.woodcuts_seen];
} __attribute__((packed));

static int land_named(void *name, int chosen, void *typed, int kind)
{
    struct landing_case landing;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&landing, sizeof landing))
        exit(1);
    g_game.turn_nation = landing.turn_nation;
    g_game.game_flags = landing.game_flags;
    __builtin_memcpy(g_nation_text, landing.nation_texts, sizeof landing.nation_texts);
    __builtin_memcpy(g_game.woodcuts_seen, landing.woodcuts_seen, sizeof landing.woodcuts_seen);
    land_ho();
    write_exactly(g_nation_text, sizeof landing.nation_texts);
    write_exactly(g_game.woodcuts_seen, sizeof landing.woodcuts_seen);
    return 0;
}

static void run_land_ho_cases(void) { run_popup_ask_cases(land_named); }

/* try_to_purchase
 * Run on a created unit's case, read first, as create_unit's runner reads it, the routine's
 * answer standing for the unit made; the kind, power and square it asks for are its own.
 * case:   the created unit's case; the current power, the power whose turn it is, the entry
 *         bought and the price never read (16-bit each); the purchase table; the current
 *         power's gold (32-bit); its start column and row (one byte each).
 * answer: the created unit's answer; the current power's gold.
 */
extern int try_to_purchase(int kind, int unused1);

#define PURCHASE_ENTRIES 6

struct purchase_case {
    i16 buyer;
    i16 turn_nation;
    i16 entry;
    i16 unread_price;
    unsigned char purchases[PURCHASE_ENTRIES][sizeof(Recruit)];
    i32 gold;
    unsigned char start_x;
    unsigned char start_y;
} __attribute__((packed));

static int unit_bought(void *name, int chosen, void *typed, int kind)
{
    struct create_case created;
    struct purchase_case purchase;
    i16 bought;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_creation(&created);
    if (!read_exactly(&purchase, sizeof purchase))
        exit(1);
    g_cur_nation = purchase.buyer;
    g_cur_nation_rec = &g_nations[purchase.buyer];
    g_game.turn_nation = purchase.turn_nation;
    __builtin_memcpy(g_recruit, purchase.purchases, sizeof purchase.purchases);
    g_nations[purchase.buyer].gold = purchase.gold;
    g_nations[purchase.buyer].start_x = purchase.start_x;
    g_nations[purchase.buyer].start_y = purchase.start_y;
    bought = (i16)try_to_purchase(purchase.entry, purchase.unread_price);
    write_the_creation(&created, bought);
    write_exactly(&g_nations[purchase.buyer].gold, 4);
    return 0;
}

static void run_try_to_purchase_cases(void) { run_popup_ask_cases(unit_bought); }

/* europe_new_wars
 * Run on a created unit's case, read first, as create_unit's runner reads it, the answer
 * standing for the unit made being nought; the routine makes its own units.
 * case:   the created unit's case; the current power (16-bit); its control byte and the
 *         level of difficulty (one byte each); the turn counter and the mother country
 *         (16-bit each); whether the current power has Benjamin Franklin (one byte); each
 *         power's flags (one byte each); each power's treaty with each power (one byte
 *         each); each power's attack strength in the field (one byte each); the current
 *         power's gold (32-bit), the others' being nought, as is the turn each war started;
 *         the generator's state (32-bit). Level L is named by SEARCH_POOL's text L % 2, power p's
 *         adjective by text (p + 1) % 2; each power's leader is DEMANDING_LEADERS's.
 * answer: the created unit's answer; the WAR_UNITS_WRITTEN unit records after the one it
 *         writes, as far as the table goes; each power's treaties, gold (32-bit) and the
 *         turn its war started (16-bit); the generator's state (32-bit).
 */
extern void europe_new_wars(void);

#define WAR_UNITS_WRITTEN 5
#define FRANKLIN_BYTE 2
#define FRANKLIN_BIT 0x08

__attribute__((weak)) unsigned char g_nation_strength[4];

struct war_case {
    i16 nation;
    signed char control;
    unsigned char difficulty;
    i16 turn;
    i16 mother_country;
    unsigned char has_franklin;
    unsigned char flags[4];
    unsigned char treaties[4][4];
    unsigned char strengths[4];
    i32 gold;
    u32 generator_state;
} __attribute__((packed));

static int war_declared(void *name, int chosen, void *typed, int kind)
{
    struct create_case created;
    struct war_case war;
    int index;
    int other;
    int first_place;
    u32 state;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    set_up_the_creation(&created);
    if (!read_exactly(&war, sizeof war))
        exit(1);
    serve_the_search_pool();
    g_cur_nation = war.nation;
    for (index = 0; index < 4; index++) {
        g_nations[index].flags = war.flags[index];
        for (other = 0; other < 4; other++)
            g_nations[index].rel[other] = war.treaties[index][other];
        g_nations[index].gold = 0;
        g_game.war_started[index] = 0;
        g_difficulty_words[index] = (i16)(index % 2);
        g_nation_adjective[index] = (i16)((index + 1) % 2);
        __builtin_memset(g_nation_text[index].leader, 0, sizeof g_nation_text[index].leader);
        __builtin_strcpy(g_nation_text[index].leader, demanding_leaders[index]);
    }
    g_difficulty_words[4] = 0;
    if (war.nation < 4) {
        g_cur_nation_rec = &g_nations[war.nation];
        g_nation_text[war.nation].control = war.control;
        g_nations[war.nation].gold = war.gold;
        if (war.has_franklin)
            g_nations[war.nation].father_bits[FRANKLIN_BYTE] |= FRANKLIN_BIT;
        else
            g_nations[war.nation].father_bits[FRANKLIN_BYTE] &= (unsigned char)~FRANKLIN_BIT;
    }
    __builtin_memcpy(g_nation_strength, war.strengths, 4);
    g_game.difficulty = war.difficulty;
    g_game.turn_counter = war.turn;
    g_game.mother_country_idx = war.mother_country;
    generator_state = war.generator_state;
    europe_new_wars();
    write_the_creation(&created, 0);
    first_place = created.unit_count < EXPLORE_UNITS ? EXPLORE_UNITS : created.unit_count;
    for (index = first_place + 1; index <= first_place + WAR_UNITS_WRITTEN; index++)
        if (index < UNIT_TABLE_CAPACITY)
            write_exactly(&g_units[index], sizeof g_units[0]);
    for (index = 0; index < 4; index++) {
        write_exactly(g_nations[index].rel, 4);
        write_exactly(&g_nations[index].gold, 4);
        write_i16(g_game.war_started[index]);
    }
    state = (u32)generator_state;
    write_exactly(&state, 4);
    return 0;
}

static void run_europe_new_wars_cases(void) { run_popup_ask_cases(war_declared); }

/* indian_make_peace
 * Run as popup_ask's runner runs it, the routine's answer standing for the popup's. The
 * original's pissed is replaced by one that reads the tribe table where the original's memory
 * has it, just after the settlement table (B7).
 * case:   the power and the tribe, the game's flags, the player's power and the mother
 *         country (16-bit each); each power's control (one byte each); the tribes' records;
 *         the powers' records; the last PEACE_SETTLEMENTS settlements' records. Tribe t's
 *         plural noun is word t % 2 and its adjective (t + 1) % 2, power p's adjective p % 2,
 *         "Rebels" word 0 and "Tories" word 1, words of the search pool.
 * answer: the tribes' records; the powers' records.
 */
#define PEACE_POWERS 4
#define PEACE_TRIBES 8
#define PEACE_SETTLEMENTS 13
#define SETTLEMENT_TABLE_RECORDS 84

extern int indian_make_peace(int nation, int tribe);

struct peace_case {
    i16 nation;
    i16 tribe;
    i16 game_flags;
    i16 player_nation;
    i16 mother_country;
    signed char controls[PEACE_POWERS];
    unsigned char tribes[PEACE_TRIBES][sizeof(Tribe)];
    unsigned char nations[PEACE_POWERS][sizeof(Nation)];
    unsigned char settlements[PEACE_SETTLEMENTS][sizeof(Settlement)];
} __attribute__((packed));

__attribute__((weak)) int pissed_as_laid_out(int tribe, int nation)
{
    int position = tribe * (int)sizeof(Tribe) + (int)__builtin_offsetof(Tribe, anger) + nation * 2;
    char *settlement_table_end = (char *)g_settlements + SETTLEMENT_TABLE_RECORDS * sizeof(Settlement);
    i16 anger;

    if (position >= 0)
        __builtin_memcpy(&anger, (char *)g_tribes + position, 2);
    else
        __builtin_memcpy(&anger, settlement_table_end + position, 2);
    return anger;
}

static int peace_made(void *name, int chosen, void *typed, int kind)
{
    struct peace_case peace;
    int index;
    int treaty;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&peace, sizeof peace))
        exit(1);
    serve_the_search_pool();
    g_game.game_flags = peace.game_flags;
    g_game.player_nation = peace.player_nation;
    g_game.mother_country_idx = peace.mother_country;
    for (index = 0; index < PEACE_POWERS; index++) {
        g_nation_text[index].control = peace.controls[index];
        g_nation_adjective[index] = (i16)(index % 2);
    }
    for (index = 0; index < PEACE_TRIBES; index++) {
        g_tribe[index].name = index % 2;
        g_tribe[index].adjective = (index + 1) % 2;
    }
    g_misc_words[MISC_REBELS] = 0;
    g_misc_words[MISC_TORIES] = 1;
    __builtin_memcpy(g_tribes, peace.tribes, sizeof peace.tribes);
    __builtin_memcpy(g_nations, peace.nations, sizeof peace.nations);
    __builtin_memcpy(&g_settlements[SETTLEMENT_TABLE_RECORDS - PEACE_SETTLEMENTS], peace.settlements,
                     sizeof peace.settlements);
    treaty = indian_make_peace(peace.nation, peace.tribe);
    write_exactly(g_tribes, sizeof peace.tribes);
    write_exactly(g_nations, sizeof peace.nations);
    return treaty;
}

static void run_indian_make_peace_cases(void) { run_popup_ask_cases(peace_made); }

/* resolve_raid
 * Run as special_kill's runner runs it, the fight's case going on with the raid's own.
 * Every tribe is named by text NAME_WORD. Where the original reads the kind of the record
 * before the unit table (B111), it reads the last colony's stock of cloth; the oracle keeps
 * other data there, so that byte is saved, holds the case's byte while the routine runs, and
 * is put back.
 * case:   the fight's case; the tribe's nation, the colony, the settlement raiding and
 *         whether the raid is forced (16-bit each); every byte of RAID_TRIBES tribes and
 *         RAID_POWERS powers; how many settlements the game counts (16-bit); every byte of
 *         RAID_SETTLEMENTS settlements and RAID_BUILDINGS buildings; the job worked in each
 *         building (one byte each); the byte read before the unit table.
 * answer: the fight's answer, nought standing for what the routine gives; every byte of the
 *         fight's colonies, the tribes, the powers and the settlements.
 */
extern void resolve_raid(int native, int colony, int settlement, int force, int unused1);

#define RAID_TRIBES 8
#define RAID_POWERS 4
#define RAID_SETTLEMENTS 4
#define RAID_BUILDINGS 42
#define RAID_UNUSED_ARGUMENT 0

struct raid_case {
    i16 arguments[4];
    unsigned char tribes[RAID_TRIBES][sizeof(Tribe)];
    unsigned char nations[RAID_POWERS][sizeof(Nation)];
    i16 settlement_count;
    unsigned char settlements[RAID_SETTLEMENTS][sizeof(Settlement)];
    unsigned char buildings[RAID_BUILDINGS][sizeof g_buildings[0]];
    signed char jobs_of_buildings[RAID_BUILDINGS];
    unsigned char byte_before_the_units;
} __attribute__((packed));

static int colony_raided(void *name, int chosen, void *typed, int kind)
{
    struct kill_case fight;
    struct raid_case raid;
    unsigned char *byte_before_the_units;
    unsigned char oracle_byte;
    int index;

    (void)name;
    (void)chosen;
    (void)typed;
    (void)kind;
    if (!read_exactly(&fight, sizeof fight) || !read_exactly(&raid, sizeof raid))
        exit(1);
    set_up_the_fight(&fight);
    for (index = 0; index < RAID_TRIBES; index++)
        g_tribe[index].name = NAME_WORD;
    __builtin_memcpy(g_tribes, raid.tribes, sizeof raid.tribes);
    __builtin_memcpy(g_nations, raid.nations, sizeof raid.nations);
    g_game.settlement_count = raid.settlement_count;
    __builtin_memcpy(g_settlements, raid.settlements, sizeof raid.settlements);
    __builtin_memcpy(g_buildings, raid.buildings, sizeof raid.buildings);
    __builtin_memcpy(g_job_of_building, raid.jobs_of_buildings, sizeof raid.jobs_of_buildings);
    byte_before_the_units =
        (unsigned char *)g_units - sizeof(Unit) + __builtin_offsetof(Unit, type);
    oracle_byte = *byte_before_the_units;
    *byte_before_the_units = raid.byte_before_the_units;
    resolve_raid(raid.arguments[0], raid.arguments[1], raid.arguments[2], raid.arguments[3],
                 RAID_UNUSED_ARGUMENT);
    *byte_before_the_units = oracle_byte;
    write_the_fight(0);
    write_exactly(g_colonies, KILL_COLONIES * sizeof g_colonies[0]);
    write_exactly(g_tribes, sizeof raid.tribes);
    write_exactly(g_nations, sizeof raid.nations);
    write_exactly(g_settlements, sizeof raid.settlements);
    return 0;
}

static void run_resolve_raid_cases(void) { run_popup_ask_cases(colony_raided); }

/* tribe_trade
 * Run as piss_off's runner runs it: tribe_burn_missions' case first, then the trade's own,
 * the unit given as the case's letters and the power, one of the four or none, as its flags.
 * The village is settlement TRADE_VILLAGE, on a map of TRADE_MAP_COLUMNS by TRADE_MAP_ROWS
 * with no colonies, and the field steps are ring_columns and ring_rows. Every other tribe
 * is nought and counts no settlements. Goods name G is the first of SEARCH_POOL's texts for
 * an even G and the second for an odd one; value word N the other way round; "Nothing" and "holds" are the first, "wagons" the second. The mood, the
 * prices and the four numbers of the message are TRADE_UNSET before the routine runs.
 * case:   the generator's state (32-bit); the tribe, its nation number as tribe_trade is
 *         given it, the level of difficulty and the amount of the last cargo moved (16-bit
 *         each); how many settlements the tribe counts (one byte); the map's terrain; the
 *         village's, the tribe's, the four powers' and the unit's records; each unit kind's
 *         holds (one byte each); what each power values each goods at (one byte each).
 * answer: before popup_ask's answer, the village's, the tribe's, the four powers' and the
 *         unit's records; what the village asks for and pays for each goods; the amount of
 *         the last cargo moved (16-bit); the generator's state (32-bit); the mood (16-bit);
 *         the four numbers of the message (32-bit each). */
#define TRADE_MAP_COLUMNS 8
#define TRADE_MAP_ROWS 8
#define TRADE_MAP_BYTES (TRADE_MAP_COLUMNS * TRADE_MAP_ROWS)
#define TRADE_VILLAGE 1
#define TRADE_UNIT_KINDS 24
#define TRADE_GOODS 16
#define TRADE_GOODS_NAMES 20
#define TRADE_VALUE_WORDS 4
#define TRADE_POWERS 4
#define TRADE_MESSAGE_NUMBERS 4
#define TRADE_UNSET 0x5a5a
#define TRADE_MISC_NOTHING 32
#define TRADE_MISC_WAGONS 41
#define TRADE_MISC_HOLDS 42

struct trade_case {
    u32 generator_state;
    i16 tribe;
    i16 tribe_nation;
    i16 difficulty;
    i16 cargo_amount;
    unsigned char settlement_count;
    unsigned char terrain[TRADE_MAP_BYTES];
    Settlement village;
    Tribe tribe_record;
    Nation powers[TRADE_POWERS];
    Unit unit;
    unsigned char holds[TRADE_UNIT_KINDS];
    unsigned char goods_values[TRADE_POWERS][TRADE_GOODS];
} __attribute__((packed));

static unsigned char trade_terrain[TRADE_MAP_BYTES];

static void set_up_the_trade(const struct trade_case *trade, int unit)
{
    int index;

    __builtin_memcpy(trade_terrain, trade->terrain, TRADE_MAP_BYTES);
    g_plane0 = trade_terrain;
    g_map_size.w = TRADE_MAP_COLUMNS;
    g_map_size.h = TRADE_MAP_ROWS;
    __builtin_memcpy(g_ring_dx, ring_columns, RING_STEPS);
    __builtin_memcpy(g_ring_dy, ring_rows, RING_STEPS);
    g_game.colony_count = 0;
    g_debug_flags = 0;
    g_settlements[TRADE_VILLAGE] = trade->village;
    g_cur_settlement = TRADE_VILLAGE;
    g_cur_settlement_rec = &g_settlements[TRADE_VILLAGE];
    __builtin_memset(g_tribes, 0, TRIBE_RECORDS * sizeof g_tribes[0]);
    __builtin_memset(g_tribe_settlement_count, 0, TRIBE_RECORDS);
    g_tribes[trade->tribe] = trade->tribe_record;
    g_tribe_settlement_count[trade->tribe] = trade->settlement_count;
    g_cur_tribe = trade->tribe;
    g_cur_tribe_rec = &g_tribes[trade->tribe];
    __builtin_memcpy(g_nations, trade->powers, sizeof trade->powers);
    g_units[unit] = trade->unit;
    for (index = 0; index < TRADE_UNIT_KINDS; index++)
        g_unit_types[index].holds = trade->holds[index];
    __builtin_memcpy(g_goods_value, trade->goods_values, sizeof trade->goods_values);
    for (index = 0; index < TRADE_GOODS_NAMES; index++)
        g_goods_name_word[index] = (i16)(index % 2);
    for (index = 0; index < TRADE_VALUE_WORDS; index++)
        g_value_word[index] = (i16)((index + 1) % 2);
    g_misc_words[TRADE_MISC_NOTHING] = 0;
    g_misc_words[TRADE_MISC_WAGONS] = 1;
    g_misc_words[TRADE_MISC_HOLDS] = 0;
    g_game.difficulty = trade->difficulty;
    g_cargo_amount = trade->cargo_amount;
    generator_state = trade->generator_state;
    g_mood = TRADE_UNSET;
    for (index = 0; index < TRADE_GOODS; index++) {
        g_native_sell[index] = TRADE_UNSET;
        g_native_buy[index] = TRADE_UNSET;
    }
    for (index = 0; index < TRADE_MESSAGE_NUMBERS; index++)
        g_text_args[index] = TRADE_UNSET;
}

static int traded(void *name, int unit, void *typed, int nation)
{
    struct trade_case trade;
    int index;
    u32 state;

    (void)name;
    (void)typed;
    read_and_set_up_the_burn();
    if (!read_exactly(&trade, sizeof trade))
        exit(1);
    set_up_the_trade(&trade, unit);
    tribe_trade(unit, TRADE_VILLAGE, nation, trade.tribe_nation);
    write_the_missions();
    write_exactly(&g_settlements[TRADE_VILLAGE], sizeof g_settlements[0]);
    write_exactly(&g_tribes[trade.tribe], sizeof g_tribes[0]);
    write_exactly(g_nations, TRADE_POWERS * sizeof g_nations[0]);
    write_exactly(&g_units[unit], sizeof g_units[0]);
    for (index = 0; index < TRADE_GOODS; index++)
        write_i16((i16)g_native_sell[index]);
    for (index = 0; index < TRADE_GOODS; index++)
        write_i16((i16)g_native_buy[index]);
    write_i16((i16)g_cargo_amount);
    state = (u32)generator_state;
    write_exactly(&state, 4);
    write_i16((i16)g_mood);
    for (index = 0; index < TRADE_MESSAGE_NUMBERS; index++)
        write_exactly(&g_text_args[index], 4);
    return 0;
}

static void run_tribe_trade_cases(void) { run_popup_ask_cases(traded); }

/* tribe_live
 * Run as tribe_trade's runner runs it, the unit given as the case's letters and the power as
 * its flags, the tribe's nation as the trade gives it. The case goes on with the visit's
 * own case:
 * case:   whether only the skill is found (16-bit); the game's seed (32-bit); the unit's
 *         speciality and the village's flags (one byte each); the tribe's drift in rum
 *         (16-bit). Speciality k is named by text k % 3 and tribe t by text t % 2.
 * answer: before popup_ask's answer, which is the skill, what tribe_trade's runner writes. */
#define LEARNING_SPECIALTIES 28
#define LEARNING_SPECIALTY_NAMES 3
#define LEARNING_TRIBE_NAMES 2
#define LEARNING_RUM 9

extern int tribe_live(int u, int nation, int tribe_nation, int just_skill);

struct learning_case {
    i16 only_finds_skill;
    i32 seed_base;
    signed char specialty;
    unsigned char village_flags;
    i16 rum_drift;
} __attribute__((packed));

static int learned(void *name, int unit, void *typed, int nation)
{
    struct trade_case trade;
    struct learning_case learning;
    int index;
    int skill;
    u32 state;

    (void)name;
    (void)typed;
    read_and_set_up_the_burn();
    if (!read_exactly(&trade, sizeof trade) || !read_exactly(&learning, sizeof learning))
        exit(1);
    set_up_the_trade(&trade, unit);
    g_seed_base = learning.seed_base;
    g_units[unit].spec = learning.specialty;
    g_settlements[TRADE_VILLAGE].flags = learning.village_flags;
    g_tribes[trade.tribe].goods_drift[LEARNING_RUM] = learning.rum_drift;
    for (index = 0; index < TRIBES_NAMED; index++)
        g_tribe[index].name = index % LEARNING_TRIBE_NAMES;
    for (index = 0; index < LEARNING_SPECIALTIES; index++)
        g_spec_recs[index].name = index % LEARNING_SPECIALTY_NAMES;
    skill = tribe_live(unit, nation, trade.tribe_nation, learning.only_finds_skill);
    write_the_missions();
    write_exactly(&g_settlements[TRADE_VILLAGE], sizeof g_settlements[0]);
    write_exactly(&g_tribes[trade.tribe], sizeof g_tribes[0]);
    write_exactly(g_nations, TRADE_POWERS * sizeof g_nations[0]);
    write_exactly(&g_units[unit], sizeof g_units[0]);
    for (index = 0; index < TRADE_GOODS; index++)
        write_i16((i16)g_native_sell[index]);
    for (index = 0; index < TRADE_GOODS; index++)
        write_i16((i16)g_native_buy[index]);
    write_i16((i16)g_cargo_amount);
    state = (u32)generator_state;
    write_exactly(&state, 4);
    write_i16((i16)g_mood);
    for (index = 0; index < TRADE_MESSAGE_NUMBERS; index++)
        write_exactly(&g_text_args[index], 4);
    return skill;
}

static void run_tribe_live_cases(void) { run_popup_ask_cases(learned); }

/* tribe_hostile
 * Run as tribe_trade's runner runs it, the unit given as the case's letters and the power as
 * its flags, the tribe's nation as the trade gives it. Every record of the first
 * MEETING_RECORDS is blank before the trade's case is set up. The case goes on with the
 * meeting's own case:
 * case:   the word before the tribe's anger with the powers, which the original reads as its
 *         anger with no power, then its anger with each power (16-bit each); the unit's owner byte and home
 *         (one byte each) and the units above and below it (16-bit each); the
 *         MEETING_RECORDS_AFTER records after it; the units counted past it and the unit
 *         selected (16-bit each); each power's count of units (one byte each); the feature
 *         plane. Tribe t's adjective is text t % 2.
 * answer: before popup_ask's answer, whether the wagons were destroyed, what tribe_trade's
 *         runner writes, then the units counted and the unit selected (16-bit each), each
 *         power's count of units, the feature plane and the first MEETING_RECORDS records. */
#define MEETING_RECORDS 20
#define MEETING_RECORDS_AFTER 3
#define MEETING_ADJECTIVES 2

extern int tribe_hostile(int unit, int settlement, int nation, int tribe);

#define MEETING_ANGERS_GIVEN 5

struct meeting_case {
    i16 angers[MEETING_ANGERS_GIVEN];
    unsigned char owner;
    signed char home;
    i16 above;
    i16 below;
    Unit records_after[MEETING_RECORDS_AFTER];
    i16 units_after;
    i16 selected_unit;
    unsigned char unit_counts[TRADE_POWERS];
    unsigned char features[TRADE_MAP_BYTES];
} __attribute__((packed));

static unsigned char meeting_features[TRADE_MAP_BYTES];

static int wagons_met(void *name, int unit, void *typed, int nation)
{
    struct trade_case trade;
    struct meeting_case meeting;
    int index;
    int destroyed;
    u32 state;

    (void)name;
    (void)typed;
    read_and_set_up_the_burn();
    if (!read_exactly(&trade, sizeof trade) || !read_exactly(&meeting, sizeof meeting))
        exit(1);
    __builtin_memset(g_units, 0, MEETING_RECORDS * sizeof g_units[0]);
    set_up_the_trade(&trade, unit);
    for (index = 0; index < MEETING_ANGERS_GIVEN; index++)
        __builtin_memcpy((char *)g_tribes[trade.tribe].anger + 2 * (index - 1), &meeting.angers[index], 2);
    g_units[unit].flags = meeting.owner;
    g_units[unit].home = meeting.home;
    g_units[unit].link = meeting.above;
    g_units[unit].link2 = meeting.below;
    for (index = 0; index < MEETING_RECORDS_AFTER; index++)
        g_units[unit + 1 + index] = meeting.records_after[index];
    g_game.unit_count = unit + 1 + meeting.units_after;
    g_game.selected_unit = meeting.selected_unit;
    __builtin_memcpy(g_nation_unit_count, meeting.unit_counts, TRADE_POWERS);
    __builtin_memcpy(meeting_features, meeting.features, TRADE_MAP_BYTES);
    g_plane1 = meeting_features;
    for (index = 0; index < TRIBES_NAMED; index++)
        g_tribe[index].adjective = index % MEETING_ADJECTIVES;
    destroyed = tribe_hostile(unit, TRADE_VILLAGE, nation, trade.tribe_nation);
    write_the_missions();
    write_exactly(&g_settlements[TRADE_VILLAGE], sizeof g_settlements[0]);
    write_exactly(&g_tribes[trade.tribe], sizeof g_tribes[0]);
    write_exactly(g_nations, TRADE_POWERS * sizeof g_nations[0]);
    write_exactly(&g_units[unit], sizeof g_units[0]);
    for (index = 0; index < TRADE_GOODS; index++)
        write_i16((i16)g_native_sell[index]);
    for (index = 0; index < TRADE_GOODS; index++)
        write_i16((i16)g_native_buy[index]);
    write_i16((i16)g_cargo_amount);
    state = (u32)generator_state;
    write_exactly(&state, 4);
    write_i16((i16)g_mood);
    for (index = 0; index < TRADE_MESSAGE_NUMBERS; index++)
        write_exactly(&g_text_args[index], 4);
    write_i16(g_game.unit_count);
    write_i16(g_game.selected_unit);
    write_exactly(g_nation_unit_count, TRADE_POWERS);
    write_exactly(meeting_features, TRADE_MAP_BYTES);
    write_exactly(g_units, MEETING_RECORDS * sizeof g_units[0]);
    return destroyed;
}

static void run_tribe_hostile_cases(void) { run_popup_ask_cases(wagons_met); }

/* nth_cargo_vessel, nth_europe_vessel, nth_land_unit, reset_colony_units,
 * reset_europe_units, num_cargo_vessels and colony_cargo_units
 * Run as find_colony's runner runs it, the number looked for given as the case's letters.
 * The square's case goes on with the stack's own case:
 * case:   the current European power (16-bit); the current colony's column and row (one
 *         byte each); the unit picked on the colony's square and in Europe (16-bit each);
 *         for each of SEARCHED_RECORDS units, its kind, the holds, job and size of that kind
 *         and its condition flags (one byte each) and the record under it (16-bit). The current
 *         colony is the first colony record, and the kinds are given their holds, jobs and
 *         sizes in order. The game counts as many colonies as units, and the colonies
 *         after the first stand where the units of the same number do.
 * answer: before popup_ask's answer, the colony square's colonists, units, units that
 *         cannot carry cargo, first unit and unit picked, and the land units in Europe and
 *         the one picked (16-bit each), the counts other than those picked starting at
 *         STACK_COUNT_BEFORE. num_cargo_vessels answers its count times 0x100 plus those
 *         damaged. */
#define STACK_UNIT_TYPES 24
#define STACK_COUNT_BEFORE 0x77
#define DAMAGED_COUNT_PLACE 0x100

__attribute__((weak)) int g_tile_colonists;
__attribute__((weak)) int g_tile_units;
__attribute__((weak)) int g_tile_noncarriers;
__attribute__((weak)) int g_tile_first_unit;
__attribute__((weak)) int g_tile_sel;
__attribute__((weak)) int g_land_unit_count;
__attribute__((weak)) int g_land_unit_index;

struct stacked_unit {
    unsigned char kind;
    unsigned char holds;
    signed char job;
    unsigned char size;
    unsigned char condition;
    i16 below;
} __attribute__((packed));

struct stack_case {
    i16 nation;
    unsigned char colony_x;
    unsigned char colony_y;
    i16 colony_picked;
    i16 europe_picked;
    struct stacked_unit units[SEARCHED_RECORDS];
} __attribute__((packed));

static void set_up_the_stack(void)
{
    struct stack_case stack;
    int record;

    set_up_the_square_searched();
    if (!read_exactly(&stack, sizeof stack))
        exit(1);
    __builtin_memset(g_units, 0, SEARCHED_RECORDS * sizeof g_units[0]);
    __builtin_memset(g_unit_types, 0, STACK_UNIT_TYPES * sizeof g_unit_types[0]);
    __builtin_memset(g_unit_type_class, 0, STACK_UNIT_TYPES);
    __builtin_memset(g_colonies, 0, SEARCHED_RECORDS * sizeof g_colonies[0]);
    g_game.colony_count = search_given.record_count;
    g_game.unit_count = search_given.record_count;
    for (record = 0; record < SEARCHED_RECORDS; record++) {
        g_colonies[record].x = search_given.records[record].x;
        g_colonies[record].y = search_given.records[record].y;
        g_units[record].x = search_given.records[record].x;
        g_units[record].y = search_given.records[record].y;
        g_units[record].link = search_given.records[record].under;
        g_units[record].link2 = stack.units[record].below;
        g_units[record].type = stack.units[record].kind;
        g_units[record].flags2 = stack.units[record].condition;
        g_unit_types[stack.units[record].kind].holds = stack.units[record].holds;
        g_unit_type_class[stack.units[record].kind] = stack.units[record].job;
        g_unit_types[stack.units[record].kind].size = stack.units[record].size;
    }
    g_colonies[0].x = stack.colony_x;
    g_colonies[0].y = stack.colony_y;
    g_cur_colony_rec = &g_colonies[0];
    g_cur_nation = stack.nation;
    g_tile_colonists = STACK_COUNT_BEFORE;
    g_tile_units = STACK_COUNT_BEFORE;
    g_tile_noncarriers = STACK_COUNT_BEFORE;
    g_tile_first_unit = STACK_COUNT_BEFORE;
    g_tile_sel = stack.colony_picked;
    g_land_unit_count = STACK_COUNT_BEFORE;
    g_land_unit_index = stack.europe_picked;
}

static void write_the_stack_counts(void)
{
    write_i16(g_tile_colonists);
    write_i16(g_tile_units);
    write_i16(g_tile_noncarriers);
    write_i16(g_tile_first_unit);
    write_i16(g_tile_sel);
    write_i16(g_land_unit_count);
    write_i16(g_land_unit_index);
}

static int count_cargo_vessels(int number)
{
    int damaged;
    int count;

    (void)number;
    count = num_cargo_vessels(&damaged);
    return count * DAMAGED_COUNT_PLACE + damaged;
}

static int count_colony_units(int number)
{
    (void)number;
    reset_colony_units();
    return 0;
}

static int count_europe_units(int number)
{
    (void)number;
    reset_europe_units();
    return 0;
}

static int count_colony_carriers(int number)
{
    (void)number;
    return colony_cargo_units();
}

#define STACK_RUNNER(routine, count)                                                       \
    static int routine##_asked(void *name, int number, void *typed, int kind)              \
    {                                                                                      \
        int answer;                                                                        \
                                                                                           \
        (void)name;                                                                        \
        (void)typed;                                                                       \
        (void)kind;                                                                        \
        set_up_the_stack();                                                                \
        answer = count(number);                                                            \
        write_the_stack_counts();                                                          \
        return answer;                                                                     \
    }                                                                                      \
    static void run_##routine##_cases(void) { run_popup_ask_cases(routine##_asked); }

STACK_RUNNER(nth_cargo_vessel, nth_cargo_vessel)
STACK_RUNNER(nth_europe_vessel, nth_europe_vessel)
STACK_RUNNER(nth_land_unit, nth_land_unit)
STACK_RUNNER(num_cargo_vessels, count_cargo_vessels)

/* stack_icon
 * Run as the stack's runners run, the letters holding the unit in the low byte, then two
 * bits of own and two of self. Each kind's icon is its number above ICON_BASE.
 * answer: the stack's counts, then the icon times ICON_PLACE plus whether more units lie
 *         below the top, which starts as ICON_MORE_BEFORE. */
#define ICON_BASE 0x20
#define ICON_PLACE 0x10
#define ICON_MORE_BEFORE 7

extern int stack_icon(int u, int own, int self, int *more);

static int icon_of_the_stack(int letters)
{
    int kind;
    int more = ICON_MORE_BEFORE;
    int icon;

    for (kind = 0; kind < STACK_UNIT_TYPES; kind++)
        g_unit_types[kind].icon = (unsigned char)(kind + ICON_BASE);
    icon = stack_icon(letters & 0xff, letters >> 8 & 3, letters >> 10 & 3, &more);
    return icon * ICON_PLACE + more;
}

STACK_RUNNER(stack_icon, icon_of_the_stack)
STACK_RUNNER(reset_colony_units, count_colony_units)
STACK_RUNNER(reset_europe_units, count_europe_units)
STACK_RUNNER(colony_cargo_units, count_colony_carriers)

/* compute_europe_parameters
 * Run as reset_europe_units' runner runs it, the ships in port, those damaged and the two
 * ship selections set beforehand to STACK_COUNT_BEFORE, SHIP_PICKED_BEFORE and
 * SHIP_HIGHLIGHTED_BEFORE.
 * answer: the ships in port times SHIPS_PLACE, plus those damaged times DAMAGED_PLACE, plus
 *         the ship picked times PICKED_PLACE, plus the ship highlighted. With at most
 *         SEARCHED_RECORDS units, each part fits its four bits. */
#define SHIP_PICKED_BEFORE 5
#define SHIP_HIGHLIGHTED_BEFORE 0xa
#define SHIPS_PLACE 0x1000
#define DAMAGED_PLACE 0x100
#define PICKED_PLACE 0x10

static int recount_the_dock(int number)
{
    (void)number;
    g_ships_in_port = STACK_COUNT_BEFORE;
    g_damaged_in_port = STACK_COUNT_BEFORE;
    g_europe_selected_ship = SHIP_PICKED_BEFORE;
    g_europe_ship_highlight = SHIP_HIGHLIGHTED_BEFORE;
    compute_europe_parameters();
    return g_ships_in_port * SHIPS_PLACE + g_damaged_in_port * DAMAGED_PLACE +
           g_europe_selected_ship * PICKED_PLACE + g_europe_ship_highlight;
}

STACK_RUNNER(compute_europe_parameters, recount_the_dock)

/* get_strength
 * Run as reset_europe_units' runner runs it, the stack's case going on with the strength's:
 * case:   the muskets in the current colony's store and the colony number asked for last
 *         (16-bit each), the first byte of the buildings of the first two colonies, then for
 *         each of SEARCHED_RECORDS units its kind, the attack of that kind and its
 *         speciality (one byte each), laid over those the stack's case gives. Both sides
 *         start with COMBAT_NOTED_BEFORE noted.
 * answer: before popup_ask's answer, the counts the stack's runners write, then both sides'
 *         flags and base strengths (16-bit each); the strength is the answer. */
#define STRENGTH_COLONIES 2
#define COMBAT_SIDES 2
#define COMBAT_NOTED_BEFORE 0x77
#define STRENGTH_MUSKETS 15

struct strength_case {
    i16 muskets;
    i16 colony_asked;
    unsigned char buildings[STRENGTH_COLONIES];
    struct {
        unsigned char kind;
        unsigned char attack;
        unsigned char specialty;
    } units[SEARCHED_RECORDS];
} __attribute__((packed));

static int strength_counted(void *name, int number, void *typed, int kind)
{
    struct strength_case strength;
    int strength_found;
    int index;

    (void)name;
    (void)number;
    (void)typed;
    (void)kind;
    set_up_the_stack();
    if (!read_exactly(&strength, sizeof strength))
        exit(1);
    g_cur_colony_rec->stock[STRENGTH_MUSKETS] = strength.muskets;
    g_cur_colony_idx = strength.colony_asked;
    for (index = 0; index < STRENGTH_COLONIES; index++)
        g_colonies[index].flags[0] = (signed char)strength.buildings[index];
    for (index = 0; index < SEARCHED_RECORDS; index++) {
        g_units[index].type = strength.units[index].kind;
        g_unit_types[strength.units[index].kind].attack = strength.units[index].attack;
        g_units[index].spec = strength.units[index].specialty;
    }
    for (index = 0; index < COMBAT_SIDES; index++) {
        g_combat_flags[index] = COMBAT_NOTED_BEFORE;
        g_combat_str[index] = COMBAT_NOTED_BEFORE;
    }
    strength_found = get_strength();
    write_the_stack_counts();
    for (index = 0; index < COMBAT_SIDES; index++)
        write_i16(g_combat_flags[index]);
    for (index = 0; index < COMBAT_SIDES; index++)
        write_i16(g_combat_str[index]);
    return strength_found;
}

static void run_get_strength_cases(void) { run_popup_ask_cases(strength_counted); }

/* compute_colony_dynamic
 * Run as reset_colony_units' runner runs it, the stack's case going on with the current
 * colony's workplaces (one byte each). Every building is the greatest of its line.
 * answer: before popup_ask's answer, the counts reset_colony_units' runner writes; then
 *         what is made, what is used, the deficits and the shortfalls, PRODUCTION_TALLIES
 *         numbers each (16-bit); then the food and the other goods of the colony's square,
 *         how much of those goods, the fishermen's catch, the rolls counted and the bells
 *         the press adds (one byte each). */
#define PRODUCTION_TALLIES 20
#define REFRESHED_BUILDINGS 42
#define LINE_ENDS (-1)

extern void compute_colony_dynamic(void);

static void write_the_tally(const int *tally)
{
    int goods;

    for (goods = 0; goods < PRODUCTION_TALLIES; goods++)
        write_i16(tally[goods]);
}

static int colony_refreshed(void *name, int number, void *typed, int kind)
{
    int building;

    (void)name;
    (void)number;
    (void)typed;
    (void)kind;
    set_up_the_stack();
    if (!read_exactly(g_cur_colony_rec->slots, WORKPLACES))
        exit(1);
    for (building = 0; building < REFRESHED_BUILDINGS; building++)
        g_buildings[building].next_level = LINE_ENDS;
    compute_colony_dynamic();
    write_the_stack_counts();
    write_the_tally(g_prod);
    write_the_tally(g_consumption);
    write_the_tally(g_deficit);
    write_the_tally(g_shortfall);
    write_exactly(&g_center_food, 1);
    write_exactly(&g_center_kind, 1);
    write_exactly(&g_center_amount, 1);
    write_exactly(&g_fish_food, 1);
    write_exactly(&g_depletion_rolls, 1);
    write_exactly(&g_bells_extra, 1);
    return 0;
}

static void run_compute_colony_dynamic_cases(void) { run_popup_ask_cases(colony_refreshed); }

/* put_down_unit, relocate_unit, make_fake_unit, make_fake_unit_2, relocate_stacked_units,
 * move_to_top, sort_stack_by_class and master_unit_in_stack
 * Run as the stack's runners run, the unit put down given as the case's letters and the
 * square it is put down on as its flags: the current colony's square for 0, the current
 * power's in Europe otherwise. The owner byte is the unit's, where there is one. make_fake_unit is given the
 * letters as its picture, the owner byte as its owner and the scenery seed as its
 * strength; make_fake_unit_2 the letters as its kind and the owner byte as its owner. For
 * those two the owner byte is put in the record after the one the unit made takes, and
 * the record it takes holds CARGO_COUNT_BEFORE_MADE. The stack's case goes on with the
 * unit's own case:
 * case:   the unit's owner byte and the terrain byte every square of the map holds (one
 *         byte each); the scenery seed (16-bit).
 * answer: after the stack's counts, the first PUT_DOWN_RECORDS units' records and the
 *         record of the kind kept for the moment, then for
 *         the feature plane and the continent plane each byte that no longer holds what
 *         every square was given, as its place and the byte (16-bit and one byte), ended by
 *         a place of -1.
 * The records after the stack's are linked to no unit. */
#define PUT_DOWN_RECORDS 6
#define PLANE_CHANGES_END -1
#define TEMPORARY_UNIT_KIND 23
#define NO_UNIT_LINKED -1
#define CARGO_COUNT_BEFORE_MADE 2

#define PUT_ON_THE_COLONY_SQUARE 0
#define EUROPE_SQUARE_OFFSET 0x14

struct put_down_case {
    unsigned char owner;
    unsigned char terrain;
    i16 scenery_seed;
} __attribute__((packed));

static void write_the_plane_changes(const unsigned char *plane, unsigned char given)
{
    int place;

    for (place = 0; place < SEARCH_PLANE_BYTES; place++) {
        if (plane[place] == given)
            continue;
        write_i16(place);
        write_exactly(&plane[place], 1);
    }
    write_i16(PLANE_CHANGES_END);
}

#define PUT_DOWN_RUNNER(routine, is_made, call)                                            \
    static int routine##_asked(void *name, int number, void *typed, int kind)              \
    {                                                                                      \
        struct put_down_case put;                                                          \
        int x;                                                                             \
        int y;                                                                             \
        int answer;                                                                        \
                                                                                           \
        (void)name;                                                                        \
        (void)typed;                                                                       \
        set_up_the_square_put_down(&put, is_made, number, kind, &x, &y);                   \
        answer = (call);                                                                   \
        write_what_was_put_down();                                                         \
        return answer;                                                                     \
    }                                                                                      \
    static void run_##routine##_cases(void) { run_popup_ask_cases(routine##_asked); }

static void set_up_the_square_put_down(struct put_down_case *given, int is_made, int number,
                                       int kind, int *x, int *y)
{
    struct put_down_case put;
    int record;

    set_up_the_stack();
    if (!read_exactly(&put, sizeof put))
        exit(1);
    *given = put;
    __builtin_memset(&g_units[SEARCHED_RECORDS], 0,
                     (PUT_DOWN_RECORDS - SEARCHED_RECORDS) * sizeof g_units[0]);
    for (record = SEARCHED_RECORDS; record < PUT_DOWN_RECORDS; record++) {
        g_units[record].link = NO_UNIT_LINKED;
        g_units[record].link2 = NO_UNIT_LINKED;
    }
    __builtin_memset(search_planes[0], put.terrain, SEARCH_PLANE_BYTES);
    if (is_made) {
        g_units[g_game.unit_count].cargo_count = CARGO_COUNT_BEFORE_MADE;
        g_units[g_game.unit_count + 1].flags = put.owner;
    } else if (number >= 0) {
        g_units[number].flags = put.owner;
    }
    g_scenery_seed = put.scenery_seed;
    *x = g_cur_nation - EUROPE_SQUARE_OFFSET;
    *y = *x;
    if (kind == PUT_ON_THE_COLONY_SQUARE) {
        *x = g_cur_colony_rec->x;
        *y = g_cur_colony_rec->y;
    }
}

static void write_what_was_put_down(void)
{
    write_the_stack_counts();
    write_exactly(g_units, PUT_DOWN_RECORDS * sizeof g_units[0]);
    write_exactly(&g_unit_types[TEMPORARY_UNIT_KIND], sizeof g_unit_types[0]);
    write_the_plane_changes(search_planes[SEARCH_FEATURE_PLANE], search_given.features);
    write_the_plane_changes(search_planes[SEARCH_CONTINENT_PLANE], search_given.continent);
}

PUT_DOWN_RUNNER(put_down_unit, 0, (put_down_unit(number, x, y), 0))
PUT_DOWN_RUNNER(relocate_unit, 0, (relocate_unit(number, x, y), 0))
PUT_DOWN_RUNNER(make_fake_unit, 1, make_fake_unit(number, x, y, put.owner, put.scenery_seed))
PUT_DOWN_RUNNER(make_fake_unit_2, 1, make_fake_unit_2(number, x, y, put.owner))
PUT_DOWN_RUNNER(relocate_stacked_units, 0, (relocate_stacked_units(number, x, y), 0))
PUT_DOWN_RUNNER(move_to_top, 0, (move_to_top(number), 0))
PUT_DOWN_RUNNER(sort_stack_by_class, 0, (sort_stack_by_class(number), 0))
PUT_DOWN_RUNNER(master_unit_in_stack, 0, master_unit_in_stack(number))

/* transit_class
 * Run as put_down_unit's runner runs it on the current power's square in Europe, which is
 * the place crossed from; the power is also the one on turn, and the offset of the place
 * crossed to is given as the case's letters. The put-down case goes on with the
 * crossing's:
 * case:   each of SEARCHED_RECORDS units' count of turns at sea (one byte each)
 * answer: what put_down_unit's runner writes. */
static int crossed(void *name, int to, void *typed, int kind)
{
    struct put_down_case put;
    unsigned char turns_at_sea[SEARCHED_RECORDS];
    int x;
    int y;
    int record;

    (void)name;
    (void)typed;
    set_up_the_square_put_down(&put, 0, to, kind, &x, &y);
    if (!read_exactly(turns_at_sea, sizeof turns_at_sea))
        exit(1);
    for (record = 0; record < SEARCHED_RECORDS; record++)
        g_units[record].counter = turns_at_sea[record];
    g_game.turn_nation = g_cur_nation;
    transit_class(-EUROPE_SQUARE_OFFSET, to);
    write_what_was_put_down();
    return 0;
}

static void run_transit_class_cases(void) { run_popup_ask_cases(crossed); }

/* The objects that hold something the system made: fonts, pointers and menus.
 * case:   the object's first OBJECT_BYTES bytes; the kind and the height of a font asked
 *         for (16-bit each); what the system answers (32-bit): the low half is a font made,
 *         the high half a font's height
 * answer: the object's bytes afterwards, how many calls were made (one byte) and the
 *         calls */
#define OBJECT_BYTES 4

struct object_case {
    unsigned char before[OBJECT_BYTES];
    i16 kind;
    i16 height;
    far_ref answer;
} __attribute__((packed));

__attribute__((weak)) unsigned MSGetTypeFont(int kind, int height)
{
    struct noted_call *note = note_call(TYPE_FONT, 0);

    note->numbers[0] = kind;
    note->numbers[1] = height;
    return (unsigned short)given.system_answer;
}

__attribute__((weak)) int MSGetTextHeight(unsigned font)
{
    note_call(TEXT_HEIGHT, 0)->numbers[0] = font;
    return (i16)(given.system_answer >> 16);
}

__attribute__((weak)) void MSReleaseFont(unsigned font) { note_call(RELEASE_FONT, 0)->numbers[0] = font; }
__attribute__((weak)) void destroy_cursor(unsigned cursor) { note_call(DESTROY_CURSOR, 0)->numbers[0] = cursor; }
__attribute__((weak)) void MSDestroyMenu(unsigned menu) { note_call(DESTROY_MENU, 0)->numbers[0] = menu; }

extern void make_font(Font *font) __asm__("_ZN4FontC1Ev");
extern void make_font_of_kind(Font *font, int kind, int height) __asm__("_ZN4FontC1Eii");
extern void unmake_font(Font *font) __asm__("_ZN4FontD1Ev");
extern void make_cursor(CursorClass *cursor) __asm__("_ZN11CursorClassC1Ev");
extern void unmake_cursor(CursorClass *cursor) __asm__("_ZN11CursorClassD1Ev");
extern void make_menu(MenuClass *menu) __asm__("_ZN9MenuClassC1Ev");
extern void unmake_menu(MenuClass *menu) __asm__("_ZN9MenuClassD1Ev");

#define OBJECT_RUNNER(routine, made) \
    static void run_##routine##_cases(void) \
    { \
        struct object_case object_given; \
        unsigned char object[OBJECT_BYTES]; \
\
        while (read_exactly(&object_given, sizeof object_given)) { \
            __builtin_memcpy(object, object_given.before, OBJECT_BYTES); \
            given.system_answer = object_given.answer; \
            __builtin_memset(noted, 0, sizeof noted); \
            calls_made = 0; \
            made; \
            write_exactly(object, OBJECT_BYTES); \
            write_exactly(&calls_made, 1); \
            write_exactly(noted, sizeof noted); \
        } \
    }

OBJECT_RUNNER(Font_ctor_1008_d478, make_font((Font *)object))
OBJECT_RUNNER(Font_ctor_1008_d9c4,
              make_font_of_kind((Font *)object, object_given.kind, object_given.height))
OBJECT_RUNNER(Font_dtor_1008_d4b5, unmake_font((Font *)object))
OBJECT_RUNNER(game_font_set_1008_cfe5,
              game_font_set_1008_cfe5((Font *)object, object_given.kind, object_given.height))
OBJECT_RUNNER(CursorClass_ctor, make_cursor((CursorClass *)object))
OBJECT_RUNNER(CursorClass_dtor, unmake_cursor((CursorClass *)object))
OBJECT_RUNNER(MenuClass_ctor, make_menu((MenuClass *)object))
OBJECT_RUNNER(MenuClass_dtor, unmake_menu((MenuClass *)object))

/* The control destructors.
 * case:   which of CHAINED_CONTROLS controls is the window object's first and which comes
 *         after each (one byte each, -1 for none), each control's id (16-bit each), which
 *         control is let go of and whether it is in the window object (one byte each),
 *         that control's kind and its handle in the system (16-bit each)
 * answer: how many calls on the system were made (one byte) and the calls; the window's
 *         first control and the control after each afterwards (one byte each, -1 for
 *         none) */
#define LARGEST_CONTROL_BYTES 128
struct control_ending_case {
    signed char first;
    signed char next[CHAINED_CONTROLS];
    i16 ids[CHAINED_CONTROLS];
    signed char ended;
    signed char in_window;
    i16 kind;
    i16 handle;
} __attribute__((packed));

static unsigned char ending_controls[CHAINED_CONTROLS][LARGEST_CONTROL_BYTES];

static DlgControl *ending_control(int which)
{
    return which < 0 ? 0 : (DlgControl *)ending_controls[which];
}

static signed char ending_control_number(const DlgControl *control)
{
    return control == 0 ? -1
                        : (signed char)(((const unsigned char *)control - ending_controls[0])
                                        / LARGEST_CONTROL_BYTES);
}

__attribute__((weak)) void MSCloseWindow(void *control)
{
    struct noted_call *note = note_call(CLOSE_CONTROL, 0);

    note->numbers[0] = ((DlgControl *)control)->kind;
    note->numbers[1] = ((DlgControl *)control)->hwnd;
}
__attribute__((weak)) void MSDisposeButton(unsigned h) { note_call(DISPOSE_BUTTON, 0)->numbers[0] = h; }
__attribute__((weak)) void MSDisposeCheck(unsigned h) { note_call(DISPOSE_CHECK_BOX, 0)->numbers[0] = h; }
__attribute__((weak)) void MSDisposeRegion(unsigned h) { note_call(DISPOSE_REGION, 0)->numbers[0] = h; }
__attribute__((weak)) void empty_1070_5d24(short h) { note_call(RELEASE_SCROLL_BAR, 0)->numbers[0] = h; }
__attribute__((weak)) void empty_1070_5a82(short h) { note_call(RELEASE_EDIT_BOX, 0)->numbers[0] = h; }
__attribute__((weak)) void listbox_release(unsigned h) { note_call(RELEASE_LIST_BOX, 0)->numbers[0] = h; }
__attribute__((weak)) void image_button_release(unsigned h) { note_call(RELEASE_IMAGE_BUTTON, 0)->numbers[0] = h; }

/* The heap group's count of the memory let go of, noted with the buttons to show which
 * comes first. The port keeps a heap's block itself and asks the system nothing about it,
 * so the unlocks of the heap's own block are left out. */
extern unsigned char unlocks_asked;

__attribute__((weak)) void MSDisposeRadio(int count, unsigned h)
{
    struct noted_call *note = note_call(DISPOSE_RADIO_BUTTONS, 0);

    note->numbers[0] = (i16)h;
    note->numbers[1] = (i16)count;
    note->numbers[2] = (unsigned char)(unlocks_asked - heap_block_unlocks_asked);
}

extern void end_control(void *control) __asm__("_ZN10DlgControlD1Ev");
extern void end_button(void *control) __asm__("_ZN7SButtonD1Ev");
extern void end_check_box(void *control) __asm__("_ZN9SCheckBoxD1Ev");
extern void end_region(void *control) __asm__("_ZN7SRegionD1Ev");
extern void end_scroll_bar(void *control) __asm__("_ZN10SScrollBarD1Ev");
extern void end_edit_box(void *control) __asm__("_ZN8SEditBoxD1Ev");
extern void end_list_box(void *control) __asm__("_ZN8SListBoxD1Ev");
extern void end_image_button_itself(void *control) __asm__("_ZN12SImageButtonD1Ev");
extern void end_radio_set_itself(void *control) __asm__("_ZN9SRadioSetD1Ev");

static void end_image_button(void *control)
{
    SImageButton *button = control;

    ((GRPort *)button->up)->win = (void *)RELEASED_PICTURE_SURFACE;
    ((GRPort *)button->down)->win = (void *)PRESSED_PICTURE_SURFACE;
    end_image_button_itself(control);
}

/* case, after the control's: how many buttons the set has and the handle of their memory
 *       (16-bit each) */
static void end_radio_set(void *control)
{
    SRadioSet *radios = control;
    i16 count_and_memory[2];

    _Static_assert(sizeof(SRadioSet) <= LARGEST_CONTROL_BYTES, "a radio set fits its place");
    read_exactly(count_and_memory, sizeof count_and_memory);
    radios->count = count_and_memory[0];
    radios->hmem = count_and_memory[1];
    unlocks_asked = 0;
    heap_block_unlocks_asked = 0;
    end_radio_set_itself(control);
}

/* SRadioSet_Show
 * The set's buttons are RADIO_SHOWN_BUTTONS list items, the window of each being the case's
 * mark of the set's memory times RADIO_MARK_STEP, plus its place.
 * case: how many buttons the set has (16-bit) and the mark of its memory (one byte)
 * answer: the calls made, as for the controls let go of */
#define RADIO_SHOWN_BUTTONS 6
#define RADIO_MARK_STEP 0x10

static ListItem radio_buttons_shown[RADIO_SHOWN_BUTTONS];

static void run_SRadioSet_Show_cases(void)
{
    struct {
        i16 count;
        unsigned char mark;
    } __attribute__((packed)) given_set;
    SRadioSet radios;
    int place;

    while (read_exactly(&given_set, sizeof given_set)) {
        for (place = 0; place < RADIO_SHOWN_BUTTONS; place++)
            radio_buttons_shown[place].hwnd = given_set.mark * RADIO_MARK_STEP + place;
        fill_with_pattern(&radios, sizeof radios, 45);
        radios.count = given_set.count;
        radios.items = radio_buttons_shown;
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        SRadioSet_Show(&radios);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

/* dialog_mnemonic, on a dialog window with a chain of CHAINED_CONTROLS controls.
 * case:   the key (one byte); which control is the window's first and which comes after
 *         each (one byte each, -1 for none); for each control its kind, key, where its key
 *         is in its title (16-bit, one byte, 16-bit), whether it can be pressed (16-bit; a
 *         push button's or a check box's, by its kind), and for a set of radio buttons how
 *         many it has (16-bit) and the mark of their memory (one byte).
 *         Control k's handle in the system is FIRST_CHAINED_HANDLE + k. The window of the
 *         button at place p of a set is the mark times RADIO_MARK_STEP plus p, and its key
 *         is mnemonic_radio_keys[] at the two bits of the mark from bit 2p.
 * answer: whether a control was pressed (16-bit), how many calls on the system were made
 *         (one byte) and the calls */
#define MNEMONIC_RADIO_BUTTONS 4

struct mnemonic_control {
    i16 kind;
    signed char hotkey;
    i16 hotkey_pos;
    i16 enabled;
    i16 radio_count;
    unsigned char radio_mark;
} __attribute__((packed));

struct mnemonic_case {
    signed char key;
    signed char first;
    signed char next[CHAINED_CONTROLS];
    struct mnemonic_control controls[CHAINED_CONTROLS];
} __attribute__((packed));

static const struct {
    char key;
    int accel;
} mnemonic_radio_keys[4] = { { 'a', 0 }, { 'a', -1 }, { 'b', 3 }, { (char)0xe1, 1 } };

static unsigned char mnemonic_controls[CHAINED_CONTROLS][LARGEST_CONTROL_BYTES];
static RadioItem mnemonic_radio_items[CHAINED_CONTROLS][MNEMONIC_RADIO_BUTTONS];

static DlgControl *mnemonic_control(int which)
{
    return which < 0 ? 0 : (DlgControl *)mnemonic_controls[which];
}

/* The run-time library lower-cases the letters A to Z alone. */
__attribute__((weak)) char *STRLWR(char *text)
{
    char *letter;

    for (letter = text; *letter != 0; letter++)
        if (*letter >= 'A' && *letter <= 'Z')
            *letter += 'a' - 'A';
    return text;
}
__attribute__((weak)) void MSPushButton(unsigned h) { note_call(PUSH_BUTTON, 0)->numbers[0] = h; }
__attribute__((weak)) void checkbox_click(unsigned h) { note_call(CLICK_CHECK_BOX, 0)->numbers[0] = h; }
__attribute__((weak)) void radio_click(unsigned h) { note_call(CLICK_RADIO_BUTTON, 0)->numbers[0] = h; }

static void set_up_mnemonic_radio_buttons(int which, const struct mnemonic_control *given_control)
{
    SRadioSet *radios = (SRadioSet *)mnemonic_control(which);
    RadioItem *items = mnemonic_radio_items[which];
    int place;

    fill_with_pattern(items, sizeof mnemonic_radio_items[which], 47 + which);
    for (place = 0; place < MNEMONIC_RADIO_BUTTONS; place++) {
        int keys = (given_control->radio_mark >> (2 * place)) & 3;

        items[place].hwnd = given_control->radio_mark * RADIO_MARK_STEP + place;
        items[place].key = mnemonic_radio_keys[keys].key;
        items[place].accel = mnemonic_radio_keys[keys].accel;
    }
    radios->count = given_control->radio_count;
    radios->items = items;
}

static void run_dialog_mnemonic_cases(void)
{
    struct mnemonic_case given;
    i16 pressed;
    int which;

    while (read_exactly(&given, sizeof given)) {
        fill_with_pattern(&window_object, sizeof window_object, 43);
        window_object.first_ctl = mnemonic_control(given.first);
        for (which = 0; which < CHAINED_CONTROLS; which++) {
            const struct mnemonic_control *given_control = &given.controls[which];
            DlgControl *control = mnemonic_control(which);

            fill_with_pattern(control, LARGEST_CONTROL_BYTES, 44 + which);
            control->next = mnemonic_control(given.next[which]);
            control->kind = given_control->kind;
            control->hotkey = given_control->hotkey;
            control->hotkey_pos = given_control->hotkey_pos;
            control->hwnd = FIRST_CHAINED_HANDLE + which;
            if (given_control->kind == 6)
                ((SButton *)control)->enabled = given_control->enabled;
            else if (given_control->kind == 2)
                ((SCheckBox *)control)->enabled = given_control->enabled;
            else if (given_control->kind == 3)
                set_up_mnemonic_radio_buttons(which, given_control);
        }
        __builtin_memset(noted, 0, sizeof noted);
        calls_made = 0;
        pressed = (i16)dialog_mnemonic(&window_object, given.key);
        write_exactly(&pressed, sizeof pressed);
        write_exactly(&calls_made, 1);
        write_exactly(noted, sizeof noted);
    }
}

#define CONTROL_ENDING_RUNNER(routine, end) \
    static void run_##routine##_cases(void) \
    { \
        struct control_ending_case given_ending; \
        DlgControl *ended; \
        int which; \
\
        while (read_exactly(&given_ending, sizeof given_ending)) { \
            fill_with_pattern(&window_object, sizeof window_object, 43); \
            fill_with_pattern(ending_controls, sizeof ending_controls, 44); \
            window_object.first_ctl = ending_control(given_ending.first); \
            for (which = 0; which < CHAINED_CONTROLS; which++) { \
                ending_control(which)->next = ending_control(given_ending.next[which]); \
                ending_control(which)->id = given_ending.ids[which]; \
            } \
            ended = ending_control(given_ending.ended); \
            ended->win = given_ending.in_window ? (void *)&window_object : 0; \
            ended->kind = given_ending.kind; \
            ended->hwnd = given_ending.handle; \
            __builtin_memset(noted, 0, sizeof noted); \
            calls_made = 0; \
            end(ended); \
            write_exactly(&calls_made, 1); \
            write_exactly(noted, sizeof noted); \
            given_ending.first = ending_control_number(window_object.first_ctl); \
            for (which = 0; which < CHAINED_CONTROLS; which++) \
                given_ending.next[which] = ending_control_number(ending_control(which)->next); \
            write_exactly(&given_ending.first, 1 + CHAINED_CONTROLS); \
        } \
    }
CONTROL_ENDING_RUNNER(DlgControl_dtor_1008_ec94, end_control)
CONTROL_ENDING_RUNNER(SButton_dtor_1008_e9d0, end_button)
CONTROL_ENDING_RUNNER(SCheckBox_dtor, end_check_box)
CONTROL_ENDING_RUNNER(SRegion_dtor_1008_ea2c, end_region)
CONTROL_ENDING_RUNNER(SScrollBar_dtor, end_scroll_bar)
CONTROL_ENDING_RUNNER(SEditBox_dtor_1050_8171, end_edit_box)
CONTROL_ENDING_RUNNER(SListBox_dtor, end_list_box)
CONTROL_ENDING_RUNNER(SImageButton_dtor_1008_e8ee, end_image_button)
CONTROL_ENDING_RUNNER(SRadioSet_dtor_1050_80a3, end_radio_set)

const struct oracle_runner window_system_runners[] = {
    { "Font_ctor_1008_d478", run_Font_ctor_1008_d478_cases },
    { "Font_ctor_1008_d9c4", run_Font_ctor_1008_d9c4_cases },
    { "Font_dtor_1008_d4b5", run_Font_dtor_1008_d4b5_cases },
    { "game_font_set_1008_cfe5", run_game_font_set_1008_cfe5_cases },
    { "CursorClass_ctor", run_CursorClass_ctor_cases },
    { "CursorClass_dtor", run_CursorClass_dtor_cases },
    { "MenuClass_ctor", run_MenuClass_ctor_cases },
    { "MenuClass_dtor", run_MenuClass_dtor_cases },
    { "win_disable_1010_e459", run_win_disable_1010_e459_cases },
    { "MSDoAllTasks_1010_e5bd", run_MSDoAllTasks_1010_e5bd_cases },
    { "win_enable_1010_e4d4", run_win_enable_1010_e4d4_cases },
    { "MSDoAllTasks_1008_ce3f", run_MSDoAllTasks_1008_ce3f_cases },
    { "MSDoAllTasks_1048_d701", run_MSDoAllTasks_1048_d701_cases },
    { "MSDoAllTasks_1050_8be7", run_MSDoAllTasks_1050_8be7_cases },
    { "MSHideWindow_of_1050_8cd8", run_MSHideWindow_of_1050_8cd8_cases },
    { "call_message_pump", run_call_message_pump_cases },
    { "MSDoAllTasks_1010_2a54", run_MSDoAllTasks_1010_2a54_cases },
    { "MSDoAllTasks_1058_bc15", run_MSDoAllTasks_1058_bc15_cases },
    { "MSHideWindow_of_1048_d4d5", run_MSHideWindow_of_1048_d4d5_cases },
    { "MSWaitTicks_1048_dbd6", run_MSWaitTicks_1048_dbd6_cases },
    { "win_center_1050_851f", run_win_center_1050_851f_cases },
    { "MSDoAllTasks_1030_e5fe", run_MSDoAllTasks_1030_e5fe_cases },
    { "MSDoAllTasks_1038_e2a2", run_MSDoAllTasks_1038_e2a2_cases },
    { "MSDoAllTasks_1040_ac99", run_MSDoAllTasks_1040_ac99_cases },
    { "MSDoAllTasks_1060_6149", run_MSDoAllTasks_1060_6149_cases },
    { "MSDoTask_1030_e630", run_MSDoTask_1030_e630_cases },
    { "MSFlushInput_1008_cefc", run_MSFlushInput_1008_cefc_cases },
    { "MSHideWindow_of_1030_e647", run_MSHideWindow_of_1030_e647_cases },
    { "MSWaitTicks_1010_e5f6", run_MSWaitTicks_1010_e5f6_cases },
    { "win_center_1030_e5d9", run_win_center_1030_e5d9_cases },
    { "win_hide_1008_d0bc", run_win_hide_1008_d0bc_cases },
    { "win_set_focus", run_win_set_focus_cases },
    { "win_show", run_win_show_cases },
    { "MSDoAllTasks_1020_ac2d", run_MSDoAllTasks_1020_ac2d_cases },
    { "MSDoAllTasks_1060_86b6", run_MSDoAllTasks_1060_86b6_cases },
    { "MSDoTask_1010_2b2a", run_MSDoTask_1010_2b2a_cases },
    { "MSDoTask_1040_a7f5", run_MSDoTask_1040_a7f5_cases },
    { "MSDoTask_1048_db08", run_MSDoTask_1048_db08_cases },
    { "MSDoTask_1050_8d23", run_MSDoTask_1050_8d23_cases },
    { "MSFlushInput_1060_6713", run_MSFlushInput_1060_6713_cases },
    { "MSGetTicks_1008_cee5", run_MSGetTicks_1008_cee5_cases },
    { "MSGetTicks_1010_2bbf", run_MSGetTicks_1010_2bbf_cases },
    { "MSGetTicks_1040_aaa0", run_MSGetTicks_1040_aaa0_cases },
    { "MSGetTicks_1060_87d0", run_MSGetTicks_1060_87d0_cases },
    { "MSHideWindow_of_1010_2b41", run_MSHideWindow_of_1010_2b41_cases },
    { "MSHideWindow_of_1040_a80c", run_MSHideWindow_of_1040_a80c_cases },
    { "MSSetFocus_of_1010_eb8f", run_MSSetFocus_of_1010_eb8f_cases },
    { "MSSetFocus_of_1048_e0cd", run_MSSetFocus_of_1048_e0cd_cases },
    { "MSShowWindow_of_1010_29c1", run_MSShowWindow_of_1010_29c1_cases },
    { "MSShowWindow_of_1050_8ff2", run_MSShowWindow_of_1050_8ff2_cases },
    { "MSShowWindow_of_1060_8623", run_MSShowWindow_of_1060_8623_cases },
    { "dialog_dispose_window_1050_906a", run_dialog_dispose_window_1050_906a_cases },
    { "EventWin_Modal", run_EventWin_Modal_cases },
    { "SuperWin_Execute", run_SuperWin_Execute_cases },
    { "win_center_1008_dacd", run_win_center_1008_dacd_cases },
    { "win_center_1010_299c", run_win_center_1010_299c_cases },
    { "win_center_1020_abcb", run_win_center_1020_abcb_cases },
    { "win_center_1040_a778", run_win_center_1040_a778_cases },
    { "win_center_1048_d80b", run_win_center_1048_d80b_cases },
    { "win_center_1060_60e7", run_win_center_1060_60e7_cases },
    { "win_disable_1050_8c93", run_win_disable_1050_8c93_cases },
    { "win_enable_1050_82e1", run_win_enable_1050_82e1_cases },
    { "MSDoAllTasks_1038_887b", run_MSDoAllTasks_1038_887b_cases },
    { "MSDoTask_1060_87e7", run_MSDoTask_1060_87e7_cases },
    { "MSDoTask_1060_add3", run_MSDoTask_1060_add3_cases },
    { "MSFlushInput_1010_e5aa", run_MSFlushInput_1010_e5aa_cases },
    { "MSFlushInput_1050_8d10", run_MSFlushInput_1050_8d10_cases },
    { "MSFlushInput_1058_bba6", run_MSFlushInput_1058_bba6_cases },
    { "MSGetTicks_1050_8cf9", run_MSGetTicks_1050_8cf9_cases },
    { "MSHideWindow_of_1010_eb6e", run_MSHideWindow_of_1010_eb6e_cases },
    { "MSHideWindow_of_1020_ac40", run_MSHideWindow_of_1020_ac40_cases },
    { "MSHideWindow_of_1060_691b", run_MSHideWindow_of_1060_691b_cases },
    { "MSHideWindow_of_1060_87fe", run_MSHideWindow_of_1060_87fe_cases },
    { "MSSetFocus_of_1008_d136", run_MSSetFocus_of_1008_d136_cases },
    { "MSSetFocus_of_1038_e53e", run_MSSetFocus_of_1038_e53e_cases },
    { "MSSetFocus_of_1040_b07b", run_MSSetFocus_of_1040_b07b_cases },
    { "MSSetFocus_of_1050_954c", run_MSSetFocus_of_1050_954c_cases },
    { "MSSetFocus_of_1058_c508", run_MSSetFocus_of_1058_c508_cases },
    { "MSSetWinTitle_of_1008_dbb3", run_MSSetWinTitle_of_1008_dbb3_cases },
    { "MSSetWinTitle_of_1010_edd2", run_MSSetWinTitle_of_1010_edd2_cases },
    { "MSSetWinTitle_of_1038_e517", run_MSSetWinTitle_of_1038_e517_cases },
    { "MSSetWinTitle_of_1058_c555", run_MSSetWinTitle_of_1058_c555_cases },
    { "MSShowWindow_of_1010_f0a0", run_MSShowWindow_of_1010_f0a0_cases },
    { "MSShowWindow_of_1020_b106", run_MSShowWindow_of_1020_b106_cases },
    { "MSShowWindow_of_1030_ef7f", run_MSShowWindow_of_1030_ef7f_cases },
    { "MSShowWindow_of_1038_8c1b", run_MSShowWindow_of_1038_8c1b_cases },
    { "MSShowWindow_of_1040_b3ca", run_MSShowWindow_of_1040_b3ca_cases },
    { "MSShowWindow_of_1048_ecce", run_MSShowWindow_of_1048_ecce_cases },
    { "MSShowWindow_of_1058_c6e8", run_MSShowWindow_of_1058_c6e8_cases },
    { "MSShowWindow_of_1060_6ce9", run_MSShowWindow_of_1060_6ce9_cases },
    { "MSWaitTicks_1010_2d59", run_MSWaitTicks_1010_2d59_cases },
    { "MSWaitTicks_1020_a9c5", run_MSWaitTicks_1020_a9c5_cases },
    { "MSWaitTicks_1038_8927", run_MSWaitTicks_1038_8927_cases },
    { "MSWaitTicks_1038_e2f1", run_MSWaitTicks_1038_e2f1_cases },
    { "dialog_dispose_window_1010_ef10", run_dialog_dispose_window_1010_ef10_cases },
    { "Screen_dtor", run_Screen_dtor_cases },
    { "EventWin_dtor_1008_d632", run_EventWin_dtor_1008_d632_cases },
    { "DialogWin_dtor_1008_e575", run_DialogWin_dtor_1008_e575_cases },
    { "GameWin_dtor_1008_d965", run_GameWin_dtor_1008_d965_cases },
    { "DebugWin_ctor", run_DebugWin_ctor_cases },
    { "DebugWin_dtor", run_DebugWin_dtor_cases },
    { "SuperWin_ctor_1020_ac8d", run_SuperWin_ctor_1020_ac8d_cases },
    /* The C port links one copy of SuperWin's constructor, from the same source as each. */
    { "SuperWin_ctor_1038_879e", run_SuperWin_ctor_1020_ac8d_cases },
    { "SuperWin_ctor_1060_6068", run_SuperWin_ctor_1020_ac8d_cases },
    { "SuperWin_dtor", run_SuperWin_dtor_cases },
    { "ColChild_ctor_1008_e67b", run_ColChild_ctor_1008_e67b_cases },
    { "ColChild_dtor_1008_e972", run_ColChild_dtor_1008_e972_cases },
    { "MapWin_ctor", run_MapWin_ctor_cases },
    { "MapWin_dtor", run_MapWin_dtor_cases },
    { "MiniWin_ctor", run_MiniWin_ctor_cases },
    { "MiniWin_dtor", run_MiniWin_dtor_cases },
    { "StatWin_ctor", run_StatWin_ctor_cases },
    { "StatWin_dtor", run_StatWin_dtor_cases },
    { "Customize_ctor", run_Customize_ctor_cases },
    { "EuropeWin_ctor", run_EuropeWin_ctor_cases },
    { "EuropeWin_dtor", run_EuropeWin_dtor_cases },
    { "ColonyWin_ctor", run_ColonyWin_ctor_cases },
    { "ColonyWin_dtor", run_ColonyWin_dtor_cases },
    { "CDControlWin_ctor", run_CDControlWin_ctor_cases },
    { "CDControlWin_dtor", run_CDControlWin_dtor_cases },
    { "LogWindow_ctor", run_LogWindow_ctor_cases },
    { "LogWindow_dtor", run_LogWindow_dtor_cases },
    { "ReportWin_ctor", run_ReportWin_ctor_cases },
    { "ReportWin_dtor", run_ReportWin_dtor_cases },
    { "ReportWin_Done", run_ReportWin_Done_cases },
    { "ReportWin_Close", run_ReportWin_Close_cases },
    { "ReportWin_OnOKClick", run_ReportWin_OnOKClick_cases },
    { "ReportWin_LeftMouseClick", run_ReportWin_LeftMouseClick_cases },
    { "ReportWin_OnTradeRouteExtraClick", run_ReportWin_OnTradeRouteExtraClick_cases },
    { "label_remove_label", run_label_remove_label_cases },
    { "europe_remove_label", run_europe_remove_label_cases },
    { "CloseBackdrop", run_CloseBackdrop_cases },
    { "OpenBackdrop", run_OpenBackdrop_cases },
    { "ColChild_InitCWin_style_ncparent", run_ColChild_InitCWin_style_ncparent_cases },
    { "ColChild_InitCWin_style_nc", run_ColChild_InitCWin_style_nc_cases },
    { "ColChild_InitCWin_nc_parent", run_ColChild_InitCWin_nc_parent_cases },
    { "ColChild_InitCWin", run_ColChild_InitCWin_cases },
    { "ColChild_InitCWin_nc", run_ColChild_InitCWin_nc_cases },
    { "ColChild_InitCWin_style", run_ColChild_InitCWin_style_cases },
    { "init_and_set_1060_9e4d", run_init_and_set_1060_9e4d_cases },
    { "init_and_set_1060_a11e", run_init_and_set_1060_a11e_cases },
    { "init_and_set_1060_988e", run_init_and_set_1060_988e_cases },
    { "init_and_set_1060_9931", run_init_and_set_1060_9931_cases },
    { "init_and_set_1060_9f01", run_init_and_set_1060_9f01_cases },
    { "init_and_set_1060_a1f6", run_init_and_set_1060_a1f6_cases },
    { "SuperWin_Init", run_SuperWin_Init_cases },
    { "PopupBoxDraw", run_PopupBoxDraw_cases },
    { "ParseFancyTextAndShow", run_ParseFancyTextAndShow_cases },
    { "draw_wrapped_text", run_draw_wrapped_text_cases },
    { "DoFancyText", run_DoFancyText_cases },
    { "drag_sprite", run_drag_sprite_cases },
    { "dispatch_click", run_dispatch_click_cases },
    { "draw_text_resource", run_draw_text_resource_cases },
    { "PediaWin_DoBuildingsArticle", run_PediaWin_DoBuildingsArticle_cases },
    { "PediaWin_DoCargoArticle", run_PediaWin_DoCargoArticle_cases },
    { "PediaWin_DoFathersArticle", run_PediaWin_DoFathersArticle_cases },
    { "PediaWin_DoJobArticle", run_PediaWin_DoJobArticle_cases },
    { "PediaWin_DoTerrainArticle", run_PediaWin_DoTerrainArticle_cases },
    { "PediaWin_Init", run_PediaWin_Init_cases },
    { "PediaWin_Init_default", run_PediaWin_Init_default_cases },
    { "MainWin_DefaultDesktop", run_MainWin_DefaultDesktop_cases },
    { "MainWin_ResetWindows", run_MainWin_ResetWindows_cases },
    { "PediaWin_ctor", run_PediaWin_ctor_cases },
    { "PediaWin_dtor", run_PediaWin_dtor_cases },
    { "Customize_dtor", run_Customize_dtor_cases },
    { "SetDifficulty_ctor", run_SetDifficulty_ctor_cases },
    { "SetDifficulty_dtor", run_SetDifficulty_dtor_cases },
    { "SetNations_ctor", run_SetNations_ctor_cases },
    { "SetNations_dtor", run_SetNations_dtor_cases },
    /* Each module's copy of a control's, a font's or a child window's constructor or
     * destructor: the C port links one, compiled from the same source as every copy. */
    { "DlgControl_dtor_1030_f0a2", run_DlgControl_dtor_1008_ec94_cases },
    { "DlgControl_dtor_1040_b177", run_DlgControl_dtor_1008_ec94_cases },
    { "DlgControl_dtor_1048_edb3", run_DlgControl_dtor_1008_ec94_cases },
    { "DlgControl_dtor_1050_92a3", run_DlgControl_dtor_1008_ec94_cases },
    { "DlgControl_dtor_1058_c46c", run_DlgControl_dtor_1008_ec94_cases },
    { "DlgControl_dtor_1068_e376", run_DlgControl_dtor_1008_ec94_cases },
    { "SButton_dtor_1030_ee2d", run_SButton_dtor_1008_e9d0_cases },
    { "SButton_dtor_1040_ad2b", run_SButton_dtor_1008_e9d0_cases },
    { "SButton_dtor_1048_eaee", run_SButton_dtor_1008_e9d0_cases },
    { "SButton_dtor_1050_81cd", run_SButton_dtor_1008_e9d0_cases },
    { "SButton_dtor_1058_bbb9", run_SButton_dtor_1008_e9d0_cases },
    { "SButton_dtor_1068_d9c9", run_SButton_dtor_1008_e9d0_cases },
    { "SEditBox_dtor_1068_e0de", run_SEditBox_dtor_1050_8171_cases },
    { "SImageButton_dtor_1048_ea6a", run_SImageButton_dtor_1008_e8ee_cases },
    { "SRegion_dtor_1050_8285", run_SRegion_dtor_1008_ea2c_cases },
    { "Font_ctor_1060_a8b0", run_Font_ctor_1008_d478_cases },
    { "Font_ctor_1068_dd36", run_Font_ctor_1008_d478_cases },
    { "Font_ctor_1050_7f9b", run_Font_ctor_1008_d9c4_cases },
    { "Font_dtor_1050_7ff9", run_Font_dtor_1008_d4b5_cases },
    { "Font_dtor_1060_a8ed", run_Font_dtor_1008_d4b5_cases },
    { "Font_dtor_1068_dd73", run_Font_dtor_1008_d4b5_cases },
    { "ColChild_ctor_1048_e93b", run_ColChild_ctor_1008_e67b_cases },
    { "ColChild_dtor_1048_eb4a", run_ColChild_dtor_1008_e972_cases },
    { "Screen_ctor", run_Screen_ctor_cases },
    { "EventWin_ctor_1008_d500", run_EventWin_ctor_1008_d500_cases },
    { "DialogWin_ctor_1008_e502", run_DialogWin_ctor_1008_e502_cases },
    { "GameWin_ctor_1008_d8ee", run_GameWin_ctor_1008_d8ee_cases },
    /* Each module's copy of a window object's base constructors and destructors: the C
     * port links one, compiled from the same source as every copy. */
    { "EventWin_ctor_1010_28a9", run_EventWin_ctor_1008_d500_cases },
    { "EventWin_ctor_1010_efd1", run_EventWin_ctor_1008_d500_cases },
    { "EventWin_ctor_1020_af50", run_EventWin_ctor_1008_d500_cases },
    { "EventWin_ctor_1030_f182", run_EventWin_ctor_1008_d500_cases },
    { "EventWin_ctor_1038_8a1d", run_EventWin_ctor_1008_d500_cases },
    { "EventWin_ctor_1040_b2a4", run_EventWin_ctor_1008_d500_cases },
    { "EventWin_ctor_1048_ebff", run_EventWin_ctor_1008_d500_cases },
    { "EventWin_ctor_1050_956d", run_EventWin_ctor_1008_d500_cases },
    { "EventWin_ctor_1058_c709", run_EventWin_ctor_1008_d500_cases },
    { "EventWin_ctor_1060_6a56", run_EventWin_ctor_1008_d500_cases },
    { "EventWin_ctor_1060_850b", run_EventWin_ctor_1008_d500_cases },
    { "EventWin_ctor_1068_e549", run_EventWin_ctor_1008_d500_cases },
    { "EventWin_dtor_1010_2a99", run_EventWin_dtor_1008_d632_cases },
    { "EventWin_dtor_1010_ef7a", run_EventWin_dtor_1008_d632_cases },
    { "EventWin_dtor_1020_b088", run_EventWin_dtor_1008_d632_cases },
    { "EventWin_dtor_1030_f251", run_EventWin_dtor_1008_d632_cases },
    { "EventWin_dtor_1038_8f42", run_EventWin_dtor_1008_d632_cases },
    { "EventWin_dtor_1040_b373", run_EventWin_dtor_1008_d632_cases },
    { "EventWin_dtor_1048_eba8", run_EventWin_dtor_1008_d632_cases },
    { "EventWin_dtor_1050_9013", run_EventWin_dtor_1008_d632_cases },
    { "EventWin_dtor_1058_c7d8", run_EventWin_dtor_1008_d632_cases },
    { "EventWin_dtor_1060_6fec", run_EventWin_dtor_1008_d632_cases },
    { "EventWin_dtor_1060_86fb", run_EventWin_dtor_1008_d632_cases },
    { "EventWin_dtor_1068_e618", run_EventWin_dtor_1008_d632_cases },
    { "DialogWin_ctor_1010_2ee7", run_DialogWin_ctor_1008_e502_cases },
    { "DialogWin_ctor_1010_ec79", run_DialogWin_ctor_1008_e502_cases },
    { "DialogWin_ctor_1020_ad8c", run_DialogWin_ctor_1008_e502_cases },
    { "DialogWin_ctor_1030_efa0", run_DialogWin_ctor_1008_e502_cases },
    { "DialogWin_ctor_1038_8b66", run_DialogWin_ctor_1008_e502_cases },
    { "DialogWin_ctor_1040_af9c", run_DialogWin_ctor_1008_e502_cases },
    { "DialogWin_ctor_1048_e757", run_DialogWin_ctor_1008_e502_cases },
    { "DialogWin_ctor_1050_9316", run_DialogWin_ctor_1008_e502_cases },
    { "DialogWin_ctor_1058_c57c", run_DialogWin_ctor_1008_e502_cases },
    { "DialogWin_ctor_1060_6c34", run_DialogWin_ctor_1008_e502_cases },
    { "DialogWin_ctor_1060_89b6", run_DialogWin_ctor_1008_e502_cases },
    { "DialogWin_ctor_1068_e299", run_DialogWin_ctor_1008_e502_cases },
    { "DialogWin_dtor_1010_2ff3", run_DialogWin_dtor_1008_e575_cases },
    { "DialogWin_dtor_1010_ec36", run_DialogWin_dtor_1008_e575_cases },
    { "DialogWin_dtor_1020_adff", run_DialogWin_dtor_1008_e575_cases },
    { "DialogWin_dtor_1030_f115", run_DialogWin_dtor_1008_e575_cases },
    { "DialogWin_dtor_1038_902c", run_DialogWin_dtor_1008_e575_cases },
    { "DialogWin_dtor_1040_b00f", run_DialogWin_dtor_1008_e575_cases },
    { "DialogWin_dtor_1048_e714", run_DialogWin_dtor_1008_e575_cases },
    { "DialogWin_dtor_1050_9260", run_DialogWin_dtor_1008_e575_cases },
    { "DialogWin_dtor_1058_c5ef", run_DialogWin_dtor_1008_e575_cases },
    { "DialogWin_dtor_1060_70d6", run_DialogWin_dtor_1008_e575_cases },
    { "DialogWin_dtor_1060_8a9f", run_DialogWin_dtor_1008_e575_cases },
    { "DialogWin_dtor_1068_e30c", run_DialogWin_dtor_1008_e575_cases },
    { "GameWin_ctor_1010_2bd6", run_GameWin_ctor_1008_d8ee_cases },
    { "GameWin_ctor_1010_e2f8", run_GameWin_ctor_1008_d8ee_cases },
    { "GameWin_ctor_1020_aa4a", run_GameWin_ctor_1008_d8ee_cases },
    { "GameWin_ctor_1030_ed63", run_GameWin_ctor_1008_d8ee_cases },
    { "GameWin_ctor_1038_89a6", run_GameWin_ctor_1008_d8ee_cases },
    { "GameWin_ctor_1040_a6a2", run_GameWin_ctor_1008_d8ee_cases },
    { "GameWin_ctor_1048_dc74", run_GameWin_ctor_1008_d8ee_cases },
    { "GameWin_ctor_1050_84a8", run_GameWin_ctor_1008_d8ee_cases },
    { "GameWin_ctor_1058_bf4a", run_GameWin_ctor_1008_d8ee_cases },
    { "GameWin_ctor_1060_69df", run_GameWin_ctor_1008_d8ee_cases },
    { "GameWin_ctor_1060_8494", run_GameWin_ctor_1008_d8ee_cases },
    { "GameWin_ctor_1068_d654", run_GameWin_ctor_1008_d8ee_cases },
    { "GameWin_dtor_1010_2daa", run_GameWin_dtor_1008_d965_cases },
    { "GameWin_dtor_1010_e273", run_GameWin_dtor_1008_d965_cases },
    { "GameWin_dtor_1020_aac1", run_GameWin_dtor_1008_d965_cases },
    { "GameWin_dtor_1030_ee89", run_GameWin_dtor_1008_d965_cases },
    { "GameWin_dtor_1038_8f99", run_GameWin_dtor_1008_d965_cases },
    { "GameWin_dtor_1040_a719", run_GameWin_dtor_1008_d965_cases },
    { "GameWin_dtor_1048_dbef", run_GameWin_dtor_1008_d965_cases },
    { "GameWin_dtor_1050_8044", run_GameWin_dtor_1008_d965_cases },
    { "GameWin_dtor_1058_bfc1", run_GameWin_dtor_1008_d965_cases },
    { "GameWin_dtor_1060_7043", run_GameWin_dtor_1008_d965_cases },
    { "GameWin_dtor_1060_8752", run_GameWin_dtor_1008_d965_cases },
    { "GameWin_dtor_1068_d6cb", run_GameWin_dtor_1008_d965_cases },
    { "DlgControl_dtor_1008_ec94", run_DlgControl_dtor_1008_ec94_cases },
    { "SButton_dtor_1008_e9d0", run_SButton_dtor_1008_e9d0_cases },
    { "SCheckBox_dtor", run_SCheckBox_dtor_cases },
    { "SRadioSet_dtor_1050_80a3", run_SRadioSet_dtor_1050_80a3_cases },
    { "SRadioSet_Show", run_SRadioSet_Show_cases },
    { "dialog_mnemonic", run_dialog_mnemonic_cases },
    { "SRegion_dtor_1008_ea2c", run_SRegion_dtor_1008_ea2c_cases },
    { "SScrollBar_dtor", run_SScrollBar_dtor_cases },
    { "SEditBox_dtor_1050_8171", run_SEditBox_dtor_1050_8171_cases },
    { "SListBox_dtor", run_SListBox_dtor_cases },
    { "SImageButton_dtor_1008_e8ee", run_SImageButton_dtor_1008_e8ee_cases },
    { "dialog_dispose_window_1020_af04", run_dialog_dispose_window_1020_af04_cases },
    { "dialog_dispose_window_1040_b09c", run_dialog_dispose_window_1040_b09c_cases },
    { "dialog_dispose_window_1048_e895", run_dialog_dispose_window_1048_e895_cases },
    { "dialog_dispose_window_1058_c529", run_dialog_dispose_window_1058_c529_cases },
    { "dialog_dispose_window_1060_6c08", run_dialog_dispose_window_1060_6c08_cases },
    { "port_validate_rect", run_port_validate_rect_cases },
    { "port_validate_rect_1008_eba9", run_port_validate_rect_1008_eba9_cases },
    { "port_validate_rect_1010_3157", run_port_validate_rect_1010_3157_cases },
    { "port_validate_rect_1010_edab", run_port_validate_rect_1010_edab_cases },
    { "port_validate_rect_1020_b0df", run_port_validate_rect_1020_b0df_cases },
    { "port_validate_rect_1030_ed3c", run_port_validate_rect_1030_ed3c_cases },
    { "port_validate_rect_1038_8b15", run_port_validate_rect_1038_8b15_cases },
    { "port_validate_rect_1038_e582", run_port_validate_rect_1038_e582_cases },
    { "port_validate_rect_1040_b27d", run_port_validate_rect_1040_b27d_cases },
    { "port_validate_rect_1050_94d4", run_port_validate_rect_1050_94d4_cases },
    { "port_validate_rect_1058_c6c1", run_port_validate_rect_1058_c6c1_cases },
    { "port_validate_rect_1060_6b4e", run_port_validate_rect_1060_6b4e_cases },
    { "port_validate_rect_1060_b0a8", run_port_validate_rect_1060_b0a8_cases },
    { "win_center_1038_8837", run_win_center_1038_8837_cases },
    { "win_center_1058_c020", run_win_center_1058_c020_cases },
    { "win_center_1060_85fe", run_win_center_1060_85fe_cases },
    { "win_disable_1008_d766", run_win_disable_1008_d766_cases },
    { "win_enable_1008_d809", run_win_enable_1008_d809_cases },
    { "win_enable_1060_6798", run_win_enable_1060_6798_cases },
    { "win_set_back_color_1008_d60e", run_win_set_back_color_1008_d60e_cases },
    { "win_set_back_color_1010_2978", run_win_set_back_color_1010_2978_cases },
    { "win_set_back_color_1048_e152", run_win_set_back_color_1048_e152_cases },
    { "win_set_back_color_1050_8f5c", run_win_set_back_color_1050_8f5c_cases },
    { "win_set_back_color_1060_85da", run_win_set_back_color_1060_85da_cases },
    { "win_set_title", run_win_set_title_cases },
    { "MSGetTextLength_1050_8391", run_MSGetTextLength_1050_8391_cases },
    { "MSGetTextLength_1058_be29", run_MSGetTextLength_1058_be29_cases },
    { "MSGetLineHeight_1050_834b", run_MSGetLineHeight_1050_834b_cases },
    { "MSGetTextLength_1010_e2d2", run_MSGetTextLength_1010_e2d2_cases },
    { "MSIsWindowMinimized_of_1048_d8ad", run_MSIsWindowMinimized_of_1048_d8ad_cases },
    { "Screen_LButtonPressed", run_Screen_LButtonPressed_cases },
    { "ctl_flag_clear", run_ctl_flag_clear_cases },
    { "ColChild_IsSmallDesktop", run_ColChild_IsSmallDesktop_cases },
    { "MSEnableItem_1048_e2dd", run_MSEnableItem_1048_e2dd_cases },
    { "MSGetTextLength_1060_6977", run_MSGetTextLength_1060_6977_cases },
    { "MSHideControl_1010_e54d", run_MSHideControl_1010_e54d_cases },
    { "MSHideControl_1060_669f", run_MSHideControl_1060_669f_cases },
    { "MSShowControl_1010_e574", run_MSShowControl_1010_e574_cases },
    { "ctl_flag_set", run_ctl_flag_set_cases },
    { "win_set_icon_1060_61b9", run_win_set_icon_1060_61b9_cases },
    { "MSShowControl_1050_8459", run_MSShowControl_1050_8459_cases },
    { "get_mouse_pos_for", run_get_mouse_pos_for_cases },
    { "win_set_icon_1058_b9ab", run_win_set_icon_1058_b9ab_cases },
    { "MSDeleteMenuItem_1008_d791", run_MSDeleteMenuItem_1008_d791_cases },
    { "MSDeleteMenuItem_1048_e2bb", run_MSDeleteMenuItem_1048_e2bb_cases },
    { "MSDeleteMenu_1060_8ff9", run_MSDeleteMenu_1060_8ff9_cases },
    { "menu_append_item", run_menu_append_item_cases },
    { "submenu_append_item", run_submenu_append_item_cases },
    { "MSEnableItem_1008_cec2", run_MSEnableItem_1008_cec2_cases },
    { "MSGetTextLength_1038_8713", run_MSGetTextLength_1038_8713_cases },
    { "MSGetTextLength_1040_44a9", run_MSGetTextLength_1040_44a9_cases },
    { "MSGetTextLength_1040_a8dd", run_MSGetTextLength_1040_a8dd_cases },
    { "MSGetTextLength_1048_dc4e", run_MSGetTextLength_1048_dc4e_cases },
    { "MSIsWindowMinimized_of_1060_67e4", run_MSIsWindowMinimized_of_1060_67e4_cases },
    { "MSShowControl_1058_c26f", run_MSShowControl_1058_c26f_cases },
    { "MSShowControl_1060_68a5", run_MSShowControl_1060_68a5_cases },
    { "Screen_ShiftKeyPressed", run_Screen_ShiftKeyPressed_cases },
    { "get_mouse_pos_for_1050_8f2b", run_get_mouse_pos_for_1050_8f2b_cases },
    { "scroll_get_range_ex_1060_adea", run_scroll_get_range_ex_1060_adea_cases },
    { "scroll_get_range_ex_1060_ae1d", run_scroll_get_range_ex_1060_ae1d_cases },
    { "submenu_of_1038_e55f", run_submenu_of_1038_e55f_cases },
    { "submenu_of_1048_e8c1", run_submenu_of_1048_e8c1_cases },
    { "submenu_of_1060_a938", run_submenu_of_1060_a938_cases },
    { "win_set_drag_height_1048_d714", run_win_set_drag_height_1048_d714_cases },
    { "win_set_drag_height_1058_bb82", run_win_set_drag_height_1058_bb82_cases },
    { "win_set_icon_1038_e196", run_win_set_icon_1038_e196_cases },
    { "win_set_icon_1048_e191", run_win_set_icon_1048_e191_cases },
    { "Screen_RButtonPressed", run_Screen_RButtonPressed_cases },
    { "is_ctrl_held", run_is_ctrl_held_cases },
    { "list_hide_items", run_list_hide_items_cases },
    { "pump_messages_syskey", run_pump_messages_syskey_cases },
    { "shift_key", run_shift_key_cases },
    { "Screen_LButtonDownNow", run_Screen_LButtonDownNow_cases },
    { "mouse_right_down_1060_a830", run_mouse_right_down_1060_a830_cases },
    { "MSIsWindowMaximized_of", run_MSIsWindowMaximized_of_cases },
    { "MSMaximizeWindow_of", run_MSMaximizeWindow_of_cases },
    { "MSRestoreWindow_of", run_MSRestoreWindow_of_cases },
    { "win_move_to_rect", run_win_move_to_rect_cases },
    { "MSGetSizeParent_of", run_MSGetSizeParent_of_cases },
    { "MSGetWinSize_of_1048_e1d6", run_MSGetWinSize_of_1048_e1d6_cases },
    { "MSSetCursor_of", run_MSSetCursor_of_cases },
    { "win_load_cursor", run_win_load_cursor_cases },
    { "MSModifyMenu_1048_e300", run_MSModifyMenu_1048_e300_cases },
    { "MSSetSBRange", run_MSSetSBRange_cases },
    { "copy_rect_to_screen", run_copy_rect_to_screen_cases },
    { "copy_rect_to_screen_1008_e5b8", run_copy_rect_to_screen_1008_e5b8_cases },
    { "copy_rect_to_screen_1010_2f5a", run_copy_rect_to_screen_1010_2f5a_cases },
    { "copy_rect_to_screen_1010_e6a4", run_copy_rect_to_screen_1010_e6a4_cases },
    { "copy_rect_to_screen_1020_ae42", run_copy_rect_to_screen_1020_ae42_cases },
    { "copy_rect_to_screen_1030_e699", run_copy_rect_to_screen_1030_e699_cases },
    { "copy_rect_to_screen_1038_888e", run_copy_rect_to_screen_1038_888e_cases },
    { "copy_rect_to_screen_1038_e38f", run_copy_rect_to_screen_1038_e38f_cases },
    { "copy_rect_to_screen_1040_af03", run_copy_rect_to_screen_1040_af03_cases },
    { "copy_rect_to_screen_1050_8bfa", run_copy_rect_to_screen_1050_8bfa_cases },
    { "DrawKingo", run_DrawKingo_cases },
    { "copy_rect_to_screen_1058_c340", run_copy_rect_to_screen_1058_c340_cases },
    { "copy_rect_to_screen_1060_631c", run_copy_rect_to_screen_1060_631c_cases },
    { "copy_rect_to_screen_1060_afe6", run_copy_rect_to_screen_1060_afe6_cases },
    { "copy_all_to_screen_1008_db30", run_copy_all_to_screen_1008_db30_cases },
    { "copy_all_to_screen_1010_2c4d", run_copy_all_to_screen_1010_2c4d_cases },
    { "copy_all_to_screen_1010_e3e6", run_copy_all_to_screen_1010_e3e6_cases },
    { "copy_all_to_screen_1020_abf0", run_copy_all_to_screen_1020_abf0_cases },
    { "copy_all_to_screen_1030_e504", run_copy_all_to_screen_1030_e504_cases },
    { "copy_all_to_screen_1038_8819", run_copy_all_to_screen_1038_8819_cases },
    { "copy_all_to_screen_1038_e428", run_copy_all_to_screen_1038_e428_cases },
    { "copy_all_to_screen_1040_abe0", run_copy_all_to_screen_1040_abe0_cases },
    { "copy_all_to_screen_1048_dd24", run_copy_all_to_screen_1048_dd24_cases },
    { "copy_all_to_screen_1050_843b", run_copy_all_to_screen_1050_843b_cases },
    { "copy_all_to_screen_1058_c1bf", run_copy_all_to_screen_1058_c1bf_cases },
    { "copy_all_to_screen_1060_610c", run_copy_all_to_screen_1060_610c_cases },
    { "copy_all_to_screen_1060_ae72", run_copy_all_to_screen_1060_ae72_cases },
    { "controls_invalidate", run_controls_invalidate_cases },
    { "win_show_and_focus_1008_dbda", run_win_show_and_focus_1008_dbda_cases },
    { "win_show_and_focus_1010_2e7f", run_win_show_and_focus_1010_2e7f_cases },
    { "win_show_and_focus_1010_e4ff", run_win_show_and_focus_1010_e4ff_cases },
    { "win_show_and_focus_1010_ecec", run_win_show_and_focus_1010_ecec_cases },
    { "win_show_and_focus_1020_aedb", run_win_show_and_focus_1020_aedb_cases },
    { "win_show_and_focus_1030_ecf6", run_win_show_and_focus_1030_ecf6_cases },
    { "win_show_and_focus_1038_8aec", run_win_show_and_focus_1038_8aec_cases },
    { "win_show_and_focus_1038_e279", run_win_show_and_focus_1038_e279_cases },
    { "win_show_and_focus_1040_ac70", run_win_show_and_focus_1040_ac70_cases },
    { "win_show_and_focus_1040_b052", run_win_show_and_focus_1040_b052_cases },
    { "win_show_and_focus_1048_d8f7", run_win_show_and_focus_1048_d8f7_cases },
    { "win_show_and_focus_1048_e7ca", run_win_show_and_focus_1048_e7ca_cases },
    { "win_show_and_focus_1050_911f", run_win_show_and_focus_1050_911f_cases },
    { "win_show_and_focus_1050_94ab", run_win_show_and_focus_1050_94ab_cases },
    { "win_show_and_focus_1058_bc47", run_win_show_and_focus_1058_bc47_cases },
    { "win_show_and_focus_1058_c4df", run_win_show_and_focus_1058_c4df_cases },
    { "win_show_and_focus_1060_6b25", run_win_show_and_focus_1060_6b25_cases },
    { "win_show_and_focus_1060_8ae2", run_win_show_and_focus_1060_8ae2_cases },
    { "win_take_focus", run_win_take_focus_cases },
    { "show_window_1008_d117", run_show_window_1008_d117_cases },
    { "show_window_1010_2af0", run_show_window_1010_2af0_cases },
    { "show_window_1010_e404", run_show_window_1010_e404_cases },
    { "show_window_1020_ac0e", run_show_window_1020_ac0e_cases },
    { "show_window_1030_e611", run_show_window_1030_e611_cases },
    { "show_window_1038_885c", run_show_window_1038_885c_cases },
    { "show_window_1040_a79d", run_show_window_1040_a79d_cases },
    { "show_window_1048_dd42", run_show_window_1048_dd42_cases },
    { "show_window_1050_8bc8", run_show_window_1050_8bc8_cases },
    { "show_window_1058_bc28", run_show_window_1058_bc28_cases },
    { "show_window_1060_612a", run_show_window_1060_612a_cases },
    { "show_window_1060_87b1", run_show_window_1060_87b1_cases },
    { "FreezeMenus", run_FreezeMenus_cases },
    { "Popup_edit_y_size", run_Popup_edit_y_size_cases },
    { "Popup_button_y_size", run_Popup_button_y_size_cases },
    { "Popup_button_x_size", run_Popup_button_x_size_cases },
    { "ctl_move", run_ctl_move_cases },
    { "MSSetSBValue", run_MSSetSBValue_cases },
    { "win_set_client_size_1060_aecf", run_win_set_client_size_1060_aecf_cases },
    { "win_set_cursor_1038_e30a", run_win_set_cursor_1038_e30a_cases },
    { "win_client_height_1048_e5aa", run_win_client_height_1048_e5aa_cases },
    { "win_client_width_1048_e585", run_win_client_width_1048_e585_cases },
    { "win_minimize_of", run_win_minimize_of_cases },
    { "win_move_to_1048_d7e4", run_win_move_to_1048_d7e4_cases },
    { "port_set_capture", run_port_set_capture_cases },
    { "port_release_capture", run_port_release_capture_cases },
    { "win_redraw_menu_bar", run_win_redraw_menu_bar_cases },
    { "win_redraw_menu_bar_1008_d7b3", run_win_redraw_menu_bar_1008_d7b3_cases },
    { "menu_init", run_menu_init_cases },
    { "cursor_load", run_cursor_load_cases },
    { "menu_insert_1048_e260", run_menu_insert_1048_e260_cases },
    { "menu_insert_auto", run_menu_insert_auto_cases },
    { "track_popup_submenu", run_track_popup_submenu_cases },
    { "track_popup_submenu_1038_e2b5", run_track_popup_submenu_1038_e2b5_cases },
    { "MapWin_RightMouseClick", run_MapWin_RightMouseClick_cases },
    { "MapWin_LeftMouseDown", run_MapWin_LeftMouseDown_cases },
    { "MapWin_TrackMouse", run_MapWin_TrackMouse_cases },
    { "europe_redraw_status", run_europe_redraw_status_cases },
    { "set_map_caption_area_map", run_set_map_caption_area_map_cases },
    { "win_set_cursor_1060_6275", run_win_set_cursor_1060_6275_cases },
    { "win_select_palette_1060_b07f", run_win_select_palette_1060_b07f_cases },
    { "MSSetEBLimit", run_MSSetEBLimit_cases },
    { "ctl_get_scroll_range", run_ctl_get_scroll_range_cases },
    { "eventwin_set_menu", run_eventwin_set_menu_cases },
    { "Popup_item_y_size", run_Popup_item_y_size_cases },
    { "Popup_set_font", run_Popup_set_font_cases },
    { "Popup_clear", run_Popup_clear_cases },
    { "Popup_ctor", run_Popup_ctor_cases },
    { "Popup_init", run_Popup_init_cases },
    { "Popup_dtor", run_Popup_dtor_cases },
    { "Popup_exec", run_Popup_exec_cases },
    { "Popup_start", run_Popup_start_cases },
    { "popup_ask", run_popup_ask_cases_through_popup_ask },
    { "popup_ask_nocancel", run_popup_ask_nocancel_cases },
    { "popup_ask_number", run_popup_ask_number_cases },
    { "run_text_dialog", run_run_text_dialog_cases },
    { "text_dialog_1008_ebd0", run_text_dialog_1008_ebd0_cases },
    { "text_dialog_1010_f161", run_text_dialog_1010_f161_cases },
    { "text_dialog_1018_b525", run_text_dialog_1018_b525_cases },
    { "text_dialog_1020_b169", run_text_dialog_1020_b169_cases },
    { "text_dialog_1020_e7b1", run_text_dialog_1020_e7b1_cases },
    { "text_dialog_1028_e598", run_text_dialog_1028_e598_cases },
    { "text_dialog_1030_f2a8", run_text_dialog_1030_f2a8_cases },
    { "text_dialog_1038_8c3c", run_text_dialog_1038_8c3c_cases },
    { "text_dialog_1048_ecef", run_text_dialog_1048_ecef_cases },
    { "text_dialog_1050_8e85", run_text_dialog_1050_8e85_cases },
    { "text_dialog_1008_e651", run_text_dialog_1008_e651_cases },
    { "text_dialog_1010_f0c1", run_text_dialog_1010_f0c1_cases },
    { "text_dialog_1018_b4fb", run_text_dialog_1018_b4fb_cases },
    { "text_dialog_1020_b05e", run_text_dialog_1020_b05e_cases },
    { "text_dialog_1020_e787", run_text_dialog_1020_e787_cases },
    { "text_dialog_1028_e56e", run_text_dialog_1028_e56e_cases },
    { "text_dialog_1030_f158", run_text_dialog_1030_f158_cases },
    { "text_dialog_1038_8b3c", run_text_dialog_1038_8b3c_cases },
    { "text_dialog_1048_e911", run_text_dialog_1048_e911_cases },
    { "show_text_dialog_1048_e3ae", run_show_text_dialog_1048_e3ae_cases },
    { "show_text_dialog_a", run_show_text_dialog_a_cases },
    { "text_dialog_1008_db8c", run_text_dialog_1008_db8c_cases },
    { "text_dialog_1010_ed45", run_text_dialog_1010_ed45_cases },
    { "text_dialog_1018_b496", run_text_dialog_1018_b496_cases },
    { "text_dialog_1020_ad65", run_text_dialog_1020_ad65_cases },
    { "text_dialog_1020_e760", run_text_dialog_1020_e760_cases },
    { "text_dialog_1028_e547", run_text_dialog_1028_e547_cases },
    { "text_dialog_1030_ef58", run_text_dialog_1030_ef58_cases },
    { "text_dialog_1038_8940", run_text_dialog_1038_8940_cases },
    { "text_dialog_1048_e6ed", run_text_dialog_1048_e6ed_cases },
    { "show_text_dialog_1008_cdf3", run_show_text_dialog_1008_cdf3_cases },
    { "show_text_dialog_1010_e528", run_show_text_dialog_1010_e528_cases },
    { "show_text_dialog_1018_b3d1", run_show_text_dialog_1018_b3d1_cases },
    { "show_text_dialog_1020_aa02", run_show_text_dialog_1020_aa02_cases },
    { "show_text_dialog_1020_e73b", run_show_text_dialog_1020_e73b_cases },
    { "show_text_dialog_1028_e48e", run_show_text_dialog_1028_e48e_cases },
    { "show_text_dialog_1030_ec0a", run_show_text_dialog_1030_ec0a_cases },
    { "show_text_dialog_1038_865b", run_show_text_dialog_1038_865b_cases },
    { "show_plain_dialog_1008_cd53", run_show_plain_dialog_1008_cd53_cases },
    { "show_plain_dialog_1010_ec06", run_show_plain_dialog_1010_ec06_cases },
    { "show_plain_dialog_1018_b41f", run_show_plain_dialog_1018_b41f_cases },
    { "show_plain_dialog_1020_a8d3", run_show_plain_dialog_1020_a8d3_cases },
    { "show_plain_dialog_1028_e43b", run_show_plain_dialog_1028_e43b_cases },
    { "show_plain_dialog_1030_ebb7", run_show_plain_dialog_1030_ebb7_cases },
    { "show_plain_dialog_1048_dde3", run_show_plain_dialog_1048_dde3_cases },
    { "text_plain_step_1010_ed15", run_text_plain_step_1010_ed15_cases },
    { "text_plain_step_1048_de5f", run_text_plain_step_1048_de5f_cases },
    { "show_plain_step_1010_e484", run_show_plain_step_1010_e484_cases },
    { "show_plain_step_1048_e8e4", run_show_plain_step_1048_e8e4_cases },
    { "show_text_dialog_1048_e35c", run_show_text_dialog_1048_e35c_cases },
    { "win_draw_text_default", run_win_draw_text_default_cases },
    { "game_text_dialog", run_game_text_dialog_cases },
    { "text_dialog_sel_b0", run_text_dialog_sel_b0_cases },
    { "text_dialog_dude", run_text_dialog_dude_cases },
    { "text_dialog_nation", run_text_dialog_nation_cases },
    { "text_dialog_tribe", run_text_dialog_tribe_cases },
    { "popm", run_popm_cases },
    { "popi", run_popi_cases },
    { "popk", run_popk_cases },
    { "ask_text_resource", run_ask_text_resource_cases },
    { "memory_check", run_memory_check_cases },
    { "test_routine", run_test_routine_cases },
    { "find_colony", run_find_colony_cases },
    { "top_unit_in_square", run_top_unit_in_square_cases },
    { "say_where", run_say_where_cases },
    { "tribe_burn_missions", run_tribe_burn_missions_cases },
    { "mission_burned", run_mission_burned_cases },
    { "mission_burned_without_a_text", run_mission_burned_without_a_text_cases },
    { "piss_off", run_piss_off_cases },
    { "village_anger", run_village_anger_cases },
    { "set_field", run_set_field_cases },
    { "pick_up_colonist", run_pick_up_colonist_cases },
    { "pick_up_invalid_colonists", run_pick_up_invalid_colonists_cases },
    { "preassign_colonist_to_field", run_preassign_colonist_to_field_cases },
    { "preassign_colonists_to_fields", run_preassign_colonists_to_fields_cases },
    { "raise_taxes", run_raise_taxes_cases },
    { "king_adjust_tax", run_king_adjust_tax_cases },
    { "europe_new_taxes", run_europe_new_taxes_cases },
    { "king_welcome", run_king_welcome_cases },
    { "intervention", run_intervention_cases },
    { "royal_edicts", run_royal_edicts_cases },
    { "route_get", run_route_get_cases },
    { "route_delete", run_route_delete_cases },
    { "choose_cargo", run_choose_cargo_cases },
    { "dest_get", run_dest_get_cases },
    { "game_colony_options", run_game_colony_options_cases },
    { "game_menu_options", run_game_menu_options_cases },
    { "game_menu_sound", run_game_menu_sound_cases },
    { "game_menu_music", run_game_menu_music_cases },
    { "game_menu_debug", run_game_menu_debug_cases },
    { "get_defense", run_get_defense_cases },
    { "best_defender", run_best_defender_cases },
    { "menaced", run_menaced_cases },
    { "coronado_colony", run_coronado_colony_cases },
    { "find_beach", run_find_beach_cases },
    { "compute_colony_dynamic", run_compute_colony_dynamic_cases },
    { "delete_village", run_delete_village_cases },
    { "kill_tribe", run_kill_tribe_cases },
    { "kill_offboard", run_kill_offboard_cases },
    { "purge_square", run_purge_square_cases },
    { "try_to_improve", run_try_to_improve_cases },
    { "orders_fortify", run_orders_fortify_cases },
    { "siege_check", run_siege_check_cases },
    { "siege_check_2", run_siege_check_2_cases },
    { "job_change_legal", run_job_change_legal_cases },
    { "ask_port", run_ask_port_cases },
    { "orders_port", run_orders_port_cases },
    { "orders_overboard", run_orders_overboard_cases },
    { "capture_cargo", run_capture_cargo_cases },
    { "special_kill", run_special_kill_cases },
    { "special_kill_stack", run_special_kill_stack_cases },
    { "free_galleon2", run_free_galleon2_cases },
    { "foreign_cargo", run_foreign_cargo_cases },
    { "explore_map_square", run_explore_map_square_cases },
    { "explore_around_square", run_explore_around_square_cases },
    { "explore_area", run_explore_area_cases },
    { "explore_square", run_explore_square_cases },
    { "create_unit", run_create_unit_cases },
    { "set_job", run_set_job_cases },
    { "try_to_set_job", run_try_to_set_job_cases },
    { "check_tut", run_check_tut_cases },
    { "colony_field_status", run_colony_field_status_cases },
    { "colony_field_table", run_colony_field_table_cases },
    { "colony_indian_table", run_colony_indian_table_cases },
    { "compute_colony_base_parameters", run_compute_colony_base_parameters_cases },
    { "compute_colony_parameters", run_compute_colony_parameters_cases },
    { "resolve_raid", run_resolve_raid_cases },
    { "unit_from_docks", run_unit_from_docks_cases },
    { "negotiate_ai", run_negotiate_ai_cases },
    { "route_name", run_route_name_cases },
    { "route_order", run_route_order_cases },
    { "route_box_parse", run_route_box_parse_cases },
    { "indian_village", run_indian_village_cases },
    { "MainWin_CanClose", run_main_win_can_close_cases },
    { "land_ho", run_land_ho_cases },
    { "try_to_purchase", run_try_to_purchase_cases },
    { "europe_new_wars", run_europe_new_wars_cases },
    { "indian_make_peace", run_indian_make_peace_cases },
    { "tribe_trade", run_tribe_trade_cases },
    { "tribe_hostile", run_tribe_hostile_cases },
    { "tribe_live", run_tribe_live_cases },
    { "europe_adjust_prices", run_europe_adjust_prices_cases },
    { "europe_init", run_europe_init_cases },
    { "nth_cargo_vessel", run_nth_cargo_vessel_cases },
    { "stack_icon", run_stack_icon_cases },
    { "nth_europe_vessel", run_nth_europe_vessel_cases },
    { "nth_land_unit", run_nth_land_unit_cases },
    { "num_cargo_vessels", run_num_cargo_vessels_cases },
    { "reset_colony_units", run_reset_colony_units_cases },
    { "reset_europe_units", run_reset_europe_units_cases },
    { "compute_europe_parameters", run_compute_europe_parameters_cases },
    { "get_strength", run_get_strength_cases },
    { "colony_cargo_units", run_colony_cargo_units_cases },
    { "put_down_unit", run_put_down_unit_cases },
    { "relocate_unit", run_relocate_unit_cases },
    { "make_fake_unit", run_make_fake_unit_cases },
    { "make_fake_unit_2", run_make_fake_unit_2_cases },
    { "relocate_stacked_units", run_relocate_stacked_units_cases },
    { "move_to_top", run_move_to_top_cases },
    { "sort_stack_by_class", run_sort_stack_by_class_cases },
    { "master_unit_in_stack", run_master_unit_in_stack_cases },
    { "transit_class", run_transit_class_cases },
    { "popup_setup_plain_1008_ce18", run_popup_setup_plain_1008_ce18_cases },
    { "popup_setup_plain_1048_e387", run_popup_setup_plain_1048_e387_cases },
    { "text_dialog_plain_1008_db4e", run_text_dialog_plain_1008_db4e_cases },
    { "text_dialog_plain_1010_ef3c", run_text_dialog_plain_1010_ef3c_cases },
    { "text_dialog_plain_1018_b4bd", run_text_dialog_plain_1018_b4bd_cases },
    { "text_dialog_plain_1020_ad27", run_text_dialog_plain_1020_ad27_cases },
    { "text_dialog_plain_1028_e509", run_text_dialog_plain_1028_e509_cases },
    { "text_dialog_plain_1030_ef1a", run_text_dialog_plain_1030_ef1a_cases },
    { "text_dialog_plain_1048_e7f3", run_text_dialog_plain_1048_e7f3_cases },
    { "popup_run_thunk_1008_cd83", run_popup_run_thunk_1008_cd83_cases },
    { "popup_run_thunk_1010_e4b1", run_popup_run_thunk_1010_e4b1_cases },
    { "popup_run_thunk_1018_b44f", run_popup_run_thunk_1018_b44f_cases },
    { "popup_run_thunk_1020_a903", run_popup_run_thunk_1020_a903_cases },
    { "popup_run_thunk_1028_e46b", run_popup_run_thunk_1028_e46b_cases },
    { "popup_run_thunk_1030_ebe7", run_popup_run_thunk_1030_ebe7_cases },
    { "popup_run_thunk_1048_de13", run_popup_run_thunk_1048_de13_cases },
    { "popup_run_default", run_popup_run_default_cases },
    { "init_water_sprites", run_init_water_sprites_cases },
    { "init_cloak_sprites", run_init_cloak_sprites_cases },
    { "init_sprites", run_init_sprites_cases },
    { "ColonyWin_build_list_add", run_ColonyWin_build_list_add_cases },
    { "DialogWin_SetDefaultControlFocus", run_DialogWin_SetDefaultControlFocus_cases },
    { "Popup_item", run_popup_script_cases },
    { "Popup_find_item", run_popup_script_cases },
    { "Popup_string", run_popup_script_cases },
    { "Popup_StringPourCalculate", run_string_pour_calculate_cases },
    { "Popup_compute_size", run_compute_size_cases },
    { "Popup_make_window", run_make_window_cases },
    { "Popup_make_controls", run_make_controls_cases },
    { "Popup_close", run_popup_close_cases },
    { "Popup_draw", run_popup_draw_cases },
    { "port_update", run_port_update_cases },
    { "Popup_StringPourDraw", run_string_pour_draw_cases },
    { "Popup_set_title", run_popup_script_cases },
    { "Popup_button", run_popup_script_cases },
    { "Popup_edit", run_popup_script_cases },
    { "Popup_set_list", run_popup_script_cases },
    { "Popup_grey", run_popup_script_cases },
    { "Popup_hilite", run_popup_script_cases },
    { "Popup_set_check", run_popup_script_cases },
    { "Popup_get_check", run_popup_script_cases },
    { "Popup_set_active", run_popup_script_cases },
    { "Popup_check", run_popup_script_cases },
    { "Popup_sprite", run_Popup_sprite_cases },
    { "list_find_by_field6", run_popup_script_cases },
    { "clear_list_bit_1", run_popup_script_cases },
    { "clear_list_bit_2", run_popup_script_cases },
    { "Popup_set_heap", run_Popup_set_heap_cases },
    { "call_relayout_handler", run_call_relayout_handler_cases },
    { "call_repaint_handler", run_call_repaint_handler_cases },
    { "call_handler_slot_1894", run_call_handler_slot_1894_cases },
    { "GameWin_Redraw", run_GameWin_Redraw_cases },
    { "MapWin_Recenter", run_MapWin_Recenter_cases },
    { "MapWin_ZoomIn", run_MapWin_ZoomIn_cases },
    { "MapWin_ZoomOut", run_MapWin_ZoomOut_cases },
    { "MapWin_Reposition", run_MapWin_Reposition_cases },
    { "MapWin_ShowMap_all", run_MapWin_ShowMap_all_cases },
    { "recenter_map_on_cursor", run_recenter_map_on_cursor_cases },
    { "ShowMap", run_ShowMap_cases },
    { "MapWin_SetZoom", run_MapWin_SetZoom_cases },
    { "MapWin_ShowMap", run_MapWin_ShowMap_cases },
    { "set_hpage", run_set_hpage_cases },
    { "set_vpage", run_set_vpage_cases },
    { "MiniWin_LeftMouseClick", run_MiniWin_LeftMouseClick_cases },
    { "MiniWin_RightMouseClick", run_MiniWin_RightMouseClick_cases },
    { "EuropeWin_Done", run_EuropeWin_Done_cases },
    { "ColonyWin_Done", run_ColonyWin_Done_cases },
    { "ShowMapRegion", run_ShowMapRegion_cases },
    { "EuropeWin_OnOKClick", run_EuropeWin_OnOKClick_cases },
    { "ColonyWin_OnOKClick", run_ColonyWin_OnOKClick_cases },
    { "EuropeWin_EuropeShowBig", run_EuropeWin_EuropeShowBig_cases },
    { "EuropeWin_Close", run_EuropeWin_Close_cases },
    { "ColonyWin_Close", run_ColonyWin_Close_cases },
    { "win_clamp_client_size", run_win_clamp_client_size_cases },
    { "PutLabel", run_PutLabel_cases },
    { "CDControlWin_DrawTrack", run_CDControlWin_DrawTrack_cases },
    { "CDControlWin_ButtonProc", run_CDControlWin_ButtonProc_cases },
    { "CDControlWin_DrawTime", run_CDControlWin_DrawTime_cases },
    { "ReportWin_ColonyReportTop", run_ReportWin_ColonyReportTop_cases },
    { "ReportWin_ShipReportTop", run_ReportWin_ShipReportTop_cases },
    { "PediaWin_DrawTitle", run_PediaWin_DrawTitle_cases },
    { "PediaWin_FillListArea", run_PediaWin_FillListArea_cases },
    { "ReportWin_ReportsReligious", run_ReportWin_ReportsReligious_cases },
    { "ReportWin_ReportsIndian", run_ReportWin_ReportsIndian_cases },
    { "ReportWin_EconReport2", run_ReportWin_EconReport2_cases },
    { "ReportWin_EconReport3", run_ReportWin_EconReport3_cases },
    { "ReportWin_TradeRoute1", run_ReportWin_TradeRoute1_cases },
    { "ReportWin_ReportsContinental", run_ReportWin_ReportsContinental_cases },
    { "ReportWin_Score", run_ReportWin_Score_cases },
    { "ReportWin_TradeRoute2", run_ReportWin_TradeRoute2_cases },
    { "Popup_do_colors", run_Popup_do_colors_cases },
    { "InfoTerrain", run_InfoTerrain_cases },
    { "InfoTerrain2", run_InfoTerrain2_cases },
    { "Customize_DrawBoxText", run_Customize_DrawBoxText_cases },
    { "StartCheat", run_StartCheat_cases },
    { "draw_sprite_with_shadow", run_draw_sprite_with_shadow_cases },
    { "PieceIconDraw", run_PieceIconDraw_cases },
    { "GenerateTerrainSprite", run_GenerateTerrainSprite_cases },
    { "draw_terrain_sprite", run_draw_terrain_sprite_cases },
    { "draw_neighbor_sprite", run_draw_neighbor_sprite_cases },
    { "draw_tile_with_overlays", run_draw_tile_with_overlays_cases },
    { "GenerateTerrainTile", run_GenerateTerrainTile_cases },
    { "map_draw_square", run_map_draw_square_cases },
    { "GenerateTerrain", run_GenerateTerrain_cases },
    { "GenerateTerrainMapRegion", run_GenerateTerrainMapRegion_cases },
    { "GenerateTerrainMap", run_GenerateTerrainMap_cases },
    { "MapWin_RevealHiddenTerrain", run_MapWin_RevealHiddenTerrain_cases },
    { "SuperWin_GoAway", run_SuperWin_GoAway_cases },
    { "load_game_file", run_load_game_file_cases },
    { "Opening_DoMonsters", run_Opening_DoMonsters_cases },
    { "Opening_UnDoMonsters", run_Opening_UnDoMonsters_cases },
    { "Opening_RefreshUpdatePort", run_Opening_RefreshUpdatePort_cases },
    { "Opening_OpeningKeys", run_Opening_OpeningKeys_cases },
    { "Opening_OpeningMouse", run_Opening_OpeningMouse_cases },
    { "RedrawSpriteSquare", run_RedrawSpriteSquare_cases },
    { "DrawSpriteSquare", run_DrawSpriteSquare_cases },
    { "key_click", run_key_click_cases },
    { "sprite_click", run_sprite_click_cases },
    { "radio_double_click", run_radio_double_click_cases },
    { "button_click", run_button_click_cases },
    { "Popup_DrawDude", run_Popup_DrawDude_cases },
    { "Popup_fill_area", run_Popup_fill_area_cases },
    { "popup_done", run_popup_done_cases },
    { "PopGuy", run_PopGuy_cases },
    { "DrawIconRow", run_DrawIconRow_cases },
    { "DrawMultiIconRow", run_DrawMultiIconRow_cases },
    { "EuropeWin_DrawMarket", run_EuropeWin_DrawMarket_cases },
    { "MapWin_UpdateTerrain", run_MapWin_UpdateTerrain_cases },
    { "MapWin_UpdateTerrain_all", run_MapWin_UpdateTerrain_all_cases },
    { "MapWin_DrawCursor", run_MapWin_DrawCursor_cases },
    { "map_draw_tile_rect", run_map_draw_tile_rect_cases },
    { "draw_marker", run_draw_marker_cases },
    { "map_draw_marker", run_map_draw_marker_cases },
    { "draw_palette_chart", run_draw_palette_chart_cases },
    { "MapWin_PieceIconDraw", run_MapWin_PieceIconDraw_cases },
    { "map_draw_unit_marks", run_map_draw_unit_marks_cases },
    { "InfoCargo", run_InfoCargo_cases },
    { "PediaWin_CargoLine", run_PediaWin_CargoLine_cases },
    { "ColonyWin_DrawMarket", run_ColonyWin_DrawMarket_cases },
    { "ColonyWin_DrawIndividual", run_ColonyWin_DrawIndividual_cases },
    { "ColonyWin_DrawFort", run_ColonyWin_DrawFort_cases },
    { "ColonyWin_DrawABuilding", run_ColonyWin_DrawABuilding_cases },
    { "ColonyWin_DrawBuildings", run_ColonyWin_DrawBuildings_cases },
    { "ColonyWin_DrawColonyShips", run_ColonyWin_DrawColonyShips_cases },
    { "ColonyWin_DrawColonyMap", run_ColonyWin_DrawColonyMap_cases },
    { "colony_change_mode", run_colony_change_mode_cases },
    { "colony_change_selected", run_colony_change_selected_cases },
    { "EuropeWin_DrawEuropeShips", run_EuropeWin_DrawEuropeShips_cases },
    { "europe_change_mode", run_europe_change_mode_cases },
    { "EuropeWin_DrawEurope", run_EuropeWin_DrawEurope_cases },
    { "draw_europe_screen", run_draw_europe_screen_cases },
    { "free_boycott", run_free_boycott_cases },
    { "EuropeWin_EuropeKeyParse", run_EuropeWin_EuropeKeyParse_cases },
    { "EuropeWin_MotherFuckinAsciiParse", run_EuropeWin_MotherFuckinAsciiParse_cases },
    { "ColonyWin_DrawColonyUnits", run_ColonyWin_DrawColonyUnits_cases },
    { "EuropeWin_DrawInbound", run_EuropeWin_DrawInbound_cases },
    { "EuropeWin_DrawOutBound", run_EuropeWin_DrawOutBound_cases },
    { "EuropeWin_DrawTransit", run_EuropeWin_DrawTransit_cases },
    { "ColonyWin_DrawATree", run_ColonyWin_DrawATree_cases },
    { "ColonyWin_DoBuildingFizzle", run_ColonyWin_DoBuildingFizzle_cases },
    { "ColonyWin_DrawProduction", run_ColonyWin_DrawProduction_cases },
    { "ColonyWin_DrawColonists", run_ColonyWin_DrawColonists_cases },
    { "PieceDraw", run_PieceDraw_cases },
    { "PieceDraw_noport", run_PieceDraw_noport_cases },
    { "GenerateUnitStack", run_GenerateUnitStack_cases },
    { "GenerateActiveUnit", run_GenerateActiveUnit_cases },
    { "GenerateUnit", run_GenerateUnit_cases },
    { "GenerateUnitsRegion", run_GenerateUnitsRegion_cases },
    { "GenerateUnits", run_GenerateUnits_cases },
    { "GameBrains_CursorUpdate", run_GameBrains_CursorUpdate_cases },
    { "ColChild_DrawTitleBar", run_ColChild_DrawTitleBar_cases },
    { "ColChild_DrawNonClient", run_ColChild_DrawNonClient_cases },
    { "FortDraw", run_FortDraw_cases },
    { "win_set_caption_1048_d48b", run_win_set_caption_1048_d48b_cases },
    { "set_window_caption", run_set_window_caption_cases },
    { "win_set_caption_1008_cf0f", run_win_set_caption_1008_cf0f_cases },
    { "game_win_set_text_1010_e756", run_game_win_set_text_1010_e756_cases },
    { "game_win_set_text_1038_dffc", run_game_win_set_text_1038_dffc_cases },
    { "DrawColonies", run_DrawColonies_cases },
    { "EuropeWin_DrawTitle", run_EuropeWin_DrawTitle_cases },
    { "ColonyWin_DrawTitle", run_ColonyWin_DrawTitle_cases },
    { "colony_window_draw_status", run_colony_window_draw_status_cases },
    { "DrawColoniesRegion", run_DrawColoniesRegion_cases },
    { "draw_colonies_view", run_draw_colonies_view_cases },
    { "EuropeWin_DrawTransitUnit", run_EuropeWin_DrawTransitUnit_cases },
    { "EuropeWin_DrawLandUnit", run_EuropeWin_DrawLandUnit_cases },
    { "EuropeWin_DrawUnits", run_EuropeWin_DrawUnits_cases },
    { "ColonyWin_DrawMakeList", run_ColonyWin_DrawMakeList_cases },
    { "ColonyWin_DrawMiscellaneous", run_ColonyWin_DrawMiscellaneous_cases },
    { "Customize_DrawIt", run_Customize_DrawIt_cases },
    { "ColChild_Center", run_ColChild_Center_cases },
    { "SetDifficulty_DrawIt", run_SetDifficulty_DrawIt_cases },
    { "SetNations_DrawIt", run_SetNations_DrawIt_cases },
    { "SetDifficulty_DoMessage", run_SetDifficulty_DoMessage_cases },
    { "SetNations_DoMessage", run_SetNations_DoMessage_cases },
    { "Customize_DoMessage", run_Customize_DoMessage_cases },
    { "SetDifficulty_LeftMouseClick", run_SetDifficulty_LeftMouseClick_cases },
    { "SetNations_LeftMouseClick", run_SetNations_LeftMouseClick_cases },
    { "Customize_LeftMouseClick", run_Customize_LeftMouseClick_cases },
    { "set_bar_page", run_set_bar_page_cases },
    { "UpdateTerrain", run_UpdateTerrain_cases },
    { "ColChild_ResizeCWin", run_ColChild_ResizeCWin_cases },
    { "ColChild_MinButton", run_ColChild_MinButton_cases },
    { "ColChild_OnMove", run_ColChild_OnMove_cases },
    { "ColChild_OnSize", run_ColChild_OnSize_cases },
    { "ColChild_DrawAll", run_ColChild_DrawAll_cases },
    { "ColChild_DragIcon", run_ColChild_DragIcon_cases },
    { "ColChild_DragIconMUp", run_ColChild_DragIconMUp_cases },
    { "ColChild_DragIconMove", run_ColChild_DragIconMove_cases },
    { "MainWin_OnMove", run_MainWin_OnMove_cases },
    { "MainWin_OnSize", run_MainWin_OnSize_cases },
    { "GamePrefs_Default", run_GamePrefs_Default_cases },
    { "ColChild_ExtractSprite", run_ColChild_ExtractSprite_cases },
    { "MainWin_MenuReleaseOrders", run_MainWin_MenuReleaseOrders_cases },
    { "MainWin_CheckMenuItems", run_MainWin_CheckMenuItems_cases },
    { "MainWin_RightMouseClick", run_MainWin_RightMouseClick_cases },
    { "ColonyWin_TimerProc", run_ColonyWin_TimerProc_cases },
    { "GameWin_ResizePort", run_GameWin_ResizePort_cases },
    { "GRPort_ResizePort", run_GRPort_ResizePort_cases },
    { "PediaWin_Done", run_PediaWin_Done_cases },
    { "ctl_get_text", run_ctl_get_text_cases },
    { "popup_get_edit_text", run_popup_get_edit_text_cases },
    { "popup_get_first_edit_text", run_popup_get_first_edit_text_cases },
    { "screen_set_ctable", run_screen_set_ctable_cases },
    { "Screen_Init", run_Screen_Init_cases },
    { "build_window_owned", run_build_window_owned_cases },
    { "build_movie_window_1060_a56b", run_build_movie_window_1060_a56b_cases },
    { "build_movie_window_1060_a5ef", run_build_movie_window_1060_a5ef_cases },
    { "EventWin_Init", run_EventWin_Init_cases },
    { "build_window_1060_9e96", run_build_window_1060_9e96_cases },
    { "build_window_1060_983a", run_build_window_1060_983a_cases },
    { "build_window_1060_98d7", run_build_window_1060_98d7_cases },
    { "GameWin_Init", run_GameWin_Init_cases },
    { "SetNations_Init", run_SetNations_Init_cases },
    { "SetDifficulty_Init", run_SetDifficulty_Init_cases },
    { "Customize_Init", run_Customize_Init_cases },
    { "set_nation", run_set_nation_cases },
    { "set_difficulty", run_set_difficulty_cases },
    { "customize", run_customize_cases },
    { "build_window_with_port", run_build_window_with_port_cases },
    { "sprite_extract_from_sheet", run_sprite_extract_from_sheet_cases },
    { "init_letter_sprites", run_init_letter_sprites_cases },
    { "scrollbar_init", run_scrollbar_init_cases },
    { "sregion_init_1010_e8bc", run_sregion_init_1010_e8bc_cases },
    { "sregion_init_1048_dfb0", run_sregion_init_1048_dfb0_cases },
    { "sregion_init_1050_894a", run_sregion_init_1050_894a_cases },
    { "checkbox_init", run_checkbox_init_cases },
    { "edit_box_init_1060_a95b", run_edit_box_init_1060_a95b_cases },
    { "edit_box_init_1060_a9bc", run_edit_box_init_1060_a9bc_cases },
    { "listbox_init", run_listbox_init_cases },
    { "image_button_init_1010_e976", run_image_button_init_1010_e976_cases },
    { "image_button_init_1040_ada4", run_image_button_init_1040_ada4_cases },
    { "image_button_init_1048_d532", run_image_button_init_1048_d532_cases },
    { "image_button_init_1058_ba40", run_image_button_init_1058_ba40_cases },
    { "image_button_init_1060_645c", run_image_button_init_1060_645c_cases },
    { "GameWin_Resize", run_GameWin_Resize_cases },
    { "SEditBox_Init", run_SEditBox_Init_cases },
    { "edit_box_create", run_edit_box_create_cases },
    { "radioset_init", run_radioset_init_cases },
    { "listbox_get_text_1050_8d5d", run_listbox_get_text_1050_8d5d_cases },
    { "obj_forward_and_count", run_obj_forward_and_count_cases },
    { "GamePrefs_LoadPrefs", run_GamePrefs_LoadPrefs_cases },
    { "GamePrefs_SavePrefs", run_GamePrefs_SavePrefs_cases },
    { "GamePrefs_ctor", run_GamePrefs_ctor_cases },
    { "GamePrefs_dtor", run_GamePrefs_dtor_cases },
    { "ctl_sel_text", run_ctl_sel_text_cases },
    { "win_hide_1050_6e73", run_win_hide_1050_6e73_cases },
    { "hide_owner_window", run_hide_owner_window_cases },
    { "PediaWin_OnOKClick", run_PediaWin_OnOKClick_cases },
    { "win_release_1010_eb42", run_win_release_1010_eb42_cases },
    { "win_release_1020_ac61", run_win_release_1020_ac61_cases },
    { "win_release_1040_acac", run_win_release_1040_acac_cases },
    { "win_release_1048_e0a1", run_win_release_1048_e0a1_cases },
    { "win_release_1050_9148", run_win_release_1050_9148_cases },
    { "win_release_1058_bca9", run_win_release_1058_bca9_cases },
    { "win_release_1060_659e", run_win_release_1060_659e_cases },
    { "GRPort_Init_wh_1008_d6e7", run_GRPort_Init_wh_1008_d6e7_cases },
    { "GRPort_Init_wh_1010_ee8c", run_GRPort_Init_wh_1010_ee8c_cases },
    { "GRPort_Init_wh_1020_af30", run_GRPort_Init_wh_1020_af30_cases },
    { "GRPort_Init_wh_1040_b0c8", run_GRPort_Init_wh_1040_b0c8_cases },
    { "GRPort_Init_wh_1048_e613", run_GRPort_Init_wh_1048_e613_cases },
    { "GRPort_Init_wh_1050_91ea", run_GRPort_Init_wh_1050_91ea_cases },
    { "GRPort_Init_wh_1058_c064", run_GRPort_Init_wh_1058_c064_cases },
    { "GRPort_Init_wh_1060_65fc", run_GRPort_Init_wh_1060_65fc_cases },
    { "GRPort_Init_wh_1060_88c7", run_GRPort_Init_wh_1060_88c7_cases },
    { "HallOfFame", run_HallOfFame_cases },
    { "redraw_map_in_mode", run_redraw_map_in_mode_cases },
    { "PieceInit", run_piece_init_over_the_case_cases },
    { "preload_pictures", run_preload_pictures_over_the_case_cases },
    { "woodcut_show", run_woodcut_show_cases },
    { "woodcut", run_woodcut_cases },
    { "show_fathers", run_show_fathers_cases },
    { "ShowFloor", run_ShowFloor_cases },
    { "declaration_of_independence", run_declaration_of_independence_cases },
    { "show_ship", run_show_ship_cases },
    { "build_check", run_build_check_cases },
    { "bloop", run_bloop_cases },
    { "island", run_island_cases },
    { "blob", run_blob_cases },
    { "blob2", run_blob2_cases },
    { "do_rivers", run_do_rivers_cases },
    { "map_analysis", run_map_analysis_cases },
    { "map_find_continents", run_map_find_continents_cases },
    { "elevate", run_elevate_cases },
    { "build_map", run_build_map_cases },
    { "Opening_DoPan", run_Opening_DoPan_cases },
    { "Opening_UnDoShip", run_Opening_UnDoShip_cases },
    { "Opening_DoCredits", run_Opening_DoCredits_cases },
    { "Opening_UnDoCredits", run_Opening_UnDoCredits_cases },
    { "Opening_DoShip", run_Opening_DoShip_cases },
    { "Opening_TimerProc", run_Opening_TimerProc_cases },
    { "ColonyWin_LoadColony", run_ColonyWin_LoadColony_cases },
    { "EuropeWin_LoadEurope", run_EuropeWin_LoadEurope_cases },
    { "KingRoom", run_KingRoom_cases },
    { "KingHowdy", run_KingHowdy_cases },
    { "show_work_buffer_dialog", run_show_work_buffer_dialog_cases },
    { "wipe_rows", run_wipe_rows_cases },
    { "DoFizzle", run_DoFizzle_cases },
    { "ShowHallOfFame", run_ShowHallOfFame_cases },
    { "hall_of_fame_with_entry", run_hall_of_fame_with_entry_cases },
};
const unsigned window_system_runner_count =
    sizeof window_system_runners / sizeof window_system_runners[0];
