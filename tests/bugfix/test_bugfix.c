/* test_bugfix.c -- the port's fixes to bugs the 1995 game shipped with, one scenario each.
 *
 * Linked with the game's own objects for the routines under test (tests/bugfix/run.py), its
 * own copies of the globals they use, and the stubs below for everything they call. It runs twice:
 * with the fixes (the default) and with PORT_ORIGINAL_BUGS=1, where each scenario must show
 * the 1995 behaviour instead -- so the test also proves the bug was there and the switch works.
 */
/* colonization.h declares the C runtime its own way, so the test takes the compiler's
 * built-ins instead of <stdio.h> and <string.h>. */
#define printf __builtin_printf
#define memset __builtin_memset

#include "port/types.h"
#include "colonization.h"
#include "units.h"
#include "jobs.h"
#include "control.h"
#include "records.h"
#include "port/bugfix.h"

/* ---- the globals the routines under test read and write: the test's own copies --------- */

Unit g_units[301];
GameState g_game;
Settlement g_settlements[84];
unsigned char g_nation_unit_count[4];
NationText g_nation_text[12];
UnitType g_unit_types[32];
Colony g_colonies[48];
Tribe g_tribes[8];
TerrainRec g_terrain_rows[32];
int g_combat_flags[2];
int g_combat_str[2];
int g_defence_colony;
int g_defence_village;
int g_terrain_defence;
Colony *g_cur_colony_rec;
RouteRec *g_cur_route_rec;
Stop *g_cur_route_stop;
int8_t g_europe_win;
unsigned char g_goods_value[4][16];

/* ---- stubs for what the routines under test call ------------------------------------- */

static int popups;
static int unloaded_to_colony;
static int cargo_left;
static int village_at_unit = -1;

int popm(char *msg, int n) { (void)msg; (void)n; popups++; return 0; }
void *memset_rtl(void *p, int c, unsigned n) { return memset(p, c, n); }
int on_map(int x, int y) { return x >= 1 && y >= 1 && x <= 56 && y <= 70; }
void feature_set(int x, int y, int mask, int on) { (void)x; (void)y; (void)mask; (void)on; }
int lost_city_at(int x, int y) { (void)x; (void)y; return 0; }
void owner_set(int x, int y, int v) { (void)x; (void)y; (void)v; }
int top_unit_in_square(int x, int y) { (void)x; (void)y; return -1; }
int is_village(int x, int y) { (void)x; (void)y; return village_at_unit; }
int find_village(int x, int y) { (void)x; (void)y; return village_at_unit; }
int is_colony(int x, int y) { (void)x; (void)y; return -1; }
int find_colony(int x, int y) { (void)x; (void)y; return -1; }
void set_colony(int colony) { g_cur_colony_rec = &g_colonies[colony]; }
int get_colony_defense(void) { return 0; }
int terrain_at(int x, int y) { (void)x; (void)y; return 0; }
int has_father(int nation, int bit) { (void)nation; (void)bit; return 0; }

int boycott(int goods) { (void)goods; return 1; }                 /* every goods is boycotted */
int find_cargo(int u, int goods) { (void)u; (void)goods; return cargo_left > 0 ? 0 : -1; }
int get_num_orders(int high) { return high ? 0 : 1; }             /* one goods to unload, none to load */
int get_order(int slot) { (void)slot; return 5; }
int get_unit_route(int u) { (void)u; return 0; }
void set_dest(int n) { (void)n; }
int get_unit_dest(int u) { (void)u; return 0; }
void set_route(int i) { (void)i; }
int is_city(int x, int y) { (void)x; (void)y; return 0; }
void set_course_for_europe(int u) { (void)u; }
void set_course_for_new_world(int u) { (void)u; }
void set_europe(int n) { (void)n; }
void end_unit_turn(int unit) { (void)unit; }
int attempt_cargo_to_colony(int u, int type, int n) { (void)u; (void)type; (void)n; unloaded_to_colony++; cargo_left--; return 1; }
int attempt_cargo_to_ship(int u, int goods, int a, int b) { (void)u; (void)goods; (void)a; (void)b; return 0; }
void EuropeWin_AttemptCargoToEurope(void *w, int u, int goods, int ask) { (void)w; (void)u; (void)goods; (void)ask; cargo_left--; }
void EuropeWin_AttemptCargoFromEurope(void *w, int u, int goods, int allowed, int ask) { (void)w; (void)u; (void)goods; (void)allowed; (void)ask; }
void sort_16x16(int n, int *payload, int *key) { (void)n; (void)payload; (void)key; }
void set_unit_dest(int u, int n) { (void)u; (void)n; }
void perform_orders_move_to(int u) { (void)u; }
void set_name_slot_1028_e412(int i, char *s) { (void)i; (void)s; }

/* ---- the checks ---------------------------------------------------------------------- */

static int failed;

static void expect(const char *what, long got, long want)
{
    int ok = got == want;
    printf("  %-58s %5ld %s\n", what, got, ok ? "ok" : "FAILED");
    if (!ok) {
        printf("      expected %ld\n", want);
        failed++;
    }
}

static void reset(void)
{
    memset(&g_game, 0, sizeof g_game);
    memset(g_units, 0, sizeof(Unit) * 301);
    memset(g_settlements, 0, sizeof g_settlements);
    memset(g_nation_unit_count, 0, 4);
    g_nation_text[0].control = CONTROL_HUMAN;
    g_nation_text[1].control = 1;
    g_game.unit_count = 10;
    g_game.settlement_count = 84;
    popups = 0;
    village_at_unit = -1;
}

/* what delete_unit leaves in the slot just past the last unit: a copy of some earlier unit */
static void leave_in_free_slot(int orders, int tools, int spec)
{
    Unit *slot = &g_units[g_game.unit_count];
    memset(slot, 0, sizeof *slot);
    slot->type = UNIT_PIONEERS;
    slot->orders = orders;
    slot->hold.w.tools = tools;
    slot->spec = spec;
}

int main(void)
{
    int fixes = port_bugfixes();
    int u;
    int clean;
    int stale;

    printf("%s\n", fixes ? "with the fixes" : "PORT_ORIGINAL_BUGS: the 1995 behaviour");

    printf("1. a stand-in defender does not inherit FORTIFIED from the free slot\n");
    reset();
    village_at_unit = 0;
    g_settlements[0].owner = 4;
    g_unit_types[0x13].defence = 1;
    leave_in_free_slot(ORDERS_NONE, 0, 0);
    u = make_fake_unit(0, 10, 10, 4, 1);
    clean = get_defense(u, 0);
    blow_fake_unit();
    leave_in_free_slot(ORDERS_FORTIFIED, 0, 0);
    u = make_fake_unit(0, 10, 10, 4, 1);
    stale = get_defense(u, 0);
    expect("its orders", g_units[u].orders, fixes ? ORDERS_NONE : ORDERS_FORTIFIED);
    blow_fake_unit();
    expect("village defence, plain slot", clean, 12);
    expect("village defence, slot left FORTIFIED", stale, fixes ? 12 : 16);

    printf("2. the computer's stand-in pioneer does not become a real colonist\n");
    reset();
    leave_in_free_slot(ORDERS_NONE, 20, 0);          /* a computer pioneer carries exactly 20 tools */
    u = make_fake_unit(0, 10, 10, 1, 0);
    g_units[u].counter = 0x63;
    use_tools(u);                                    /* as perform_orders_road does when the work lands */
    blow_fake_unit();
    expect("units after the stand-in is released", g_game.unit_count, fixes ? 10 : 11);
    expect("type left in that slot", g_units[10].type, fixes ? UNIT_TEMPORARY : UNIT_COLONISTS);

    printf("3. a pioneer with fewer than 20 tools ends at 0, it does not wrap\n");
    reset();
    g_units[3].type = UNIT_PIONEERS;
    g_units[3].flags = 1;
    g_units[3].hold.w.tools = 10;
    use_tools(3);
    expect("tools", g_units[3].hold.w.tools, fixes ? 0 : 246);
    expect("type", g_units[3].type, fixes ? UNIT_COLONISTS : UNIT_PIONEERS);
    g_units[4].type = UNIT_PIONEERS;
    g_units[4].flags = 0;
    g_units[4].hold.w.tools = 100;
    use_tools(4);
    expect("an ordinary pioneer: 100 tools less 20", g_units[4].hold.w.tools, 80);
    expect("an ordinary pioneer keeps its type", g_units[4].type, UNIT_PIONEERS);
    g_units[5].type = UNIT_PIONEERS;
    g_units[5].flags = 0;
    g_units[5].hold.w.tools = 20;
    use_tools(5);
    expect("the last 20 tools: reverts to a colonist", g_units[5].type, UNIT_COLONISTS);
    expect("and the player is told once", popups, 1);

    printf("4. a trade route unloads boycotted goods at a colony\n");
    reset();
    {
        static RouteRec route;
        route.count = 2;
        route.stops[0].colony = 0;
        route.stops[1].colony = 1;
        g_cur_route_rec = &route;
        g_cur_route_stop = &route.stops[0];
        g_colonies[0].x = 20;
        g_colonies[0].y = 20;
        g_units[1].type = UNIT_WAGON_TRAIN;
        g_units[1].orders = ORDERS_TRADE_ROUTE;
        g_units[1].x = 20;
        g_units[1].y = 20;
        g_units[1].cargo_count = 1;
        g_unit_types[UNIT_WAGON_TRAIN].holds = 2;
        cargo_left = 1;
        unloaded_to_colony = 0;
        perform_orders_route(1, 1);
        expect("loads put into the colony", unloaded_to_colony, fixes ? 1 : 0);
    }

    printf("%s\n", failed ? "bugfix test FAILED" : "bugfix test ok");
    return failed ? 1 : 0;
}
