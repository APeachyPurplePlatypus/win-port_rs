/* placeholders.c -- oracle runners for the routines that do nothing.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

extern void empty_1008_1572(void);
extern void empty_1008_4bec(void);
extern void empty_1008_b346(void);
extern void empty_1008_b354(void);
extern void empty_1010_a7b9(void);
extern void empty_1010_bdc0(void);
extern void empty_1010_bdce(void);
extern void empty_1010_bddc(void);
extern void empty_1010_be06(void);
extern void empty_1010_be14(void);
extern void empty_1010_be22(void);
extern void empty_1010_be30(void);
extern void empty_1010_be5a(void);
extern void empty_1010_be68(void);
extern void empty_1010_be76(void);
extern void empty_1010_be84(void);
extern void empty_1010_be92(void);
extern void empty_1010_bea0(void);
extern void empty_1010_beff(void);
extern void empty_1010_bf1b(void);
extern void empty_1010_bf29(void);
extern void empty_1010_d77c(void);
extern void empty_1010_d78a(void);
extern void empty_1010_d798(void);
extern void empty_1010_d7a6(void);
extern void empty_1010_d7b4(void);
extern void empty_1010_d7c2(void);
extern void empty_1010_d7d0(void);
extern void empty_1010_d7de(void);
extern void empty_1010_d7ec(void);
extern void empty_1010_e0c7(void);
extern void empty_1010_e0d5(void);
extern void empty_1010_e0e3(void);
extern void empty_1010_e0f1(void);
extern void empty_1010_e0ff(void);
extern void empty_1010_e10d(void);
extern void empty_1010_e11b(void);
extern void empty_1010_e129(void);
extern void empty_1010_e137(void);
extern void empty_1010_e180(void);
extern void empty_1010_e18e(void);
extern void empty_1010_e19c(void);
extern void empty_1010_e1aa(void);
extern void empty_1010_e1b8(void);
extern void empty_1018_410e(void);
extern void empty_1020_82b9(void);
extern void empty_1020_9a51(void);
extern void empty_1028_ccea(void);
extern void empty_1038_af70(void);
extern void empty_1038_afd4(void);
extern void empty_1038_b26f(void);
extern void empty_1040_7cf7(void);
extern void empty_1040_7d2d(void);
extern void empty_1040_7d72(void);
extern void empty_1040_84e9(void);
extern void empty_1040_84f7(void);
extern void empty_1040_8505(void);
extern void empty_1048_3a13(void);
extern void empty_1048_3a21(void);
extern void empty_1048_4ee9(void);
extern void empty_1048_5705(void);
extern void empty_1048_5713(void);
extern void empty_1048_5721(void);
extern void empty_1048_572f(void);
extern void empty_1048_5fd7(void);
extern void empty_1048_772d(void);
extern void empty_1048_773b(void);
extern void empty_1048_7749(void);
extern void empty_1048_d47d(void);
extern void empty_1050_6f21(void);
extern void empty_1060_08c1(void);
extern void empty_1010_bdf8(int unused);
extern void empty_1010_be3e(int unused);
extern void empty_1040_a184(int unused);
extern void empty_1010_bf37(int first_unused, int second_unused);
extern void empty_1038_af7e(int first_unused, int second_unused);

/* There is nothing to compare but that the routine comes back.
 * case: two numbers to hand over, to the routines that take any (16-bit each)
 * answer: one byte of truth */
static void run_empty_1008_1572_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1008_1572();
        write_truth(1);
    }
}

static void run_empty_1008_4bec_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1008_4bec();
        write_truth(1);
    }
}

static void run_empty_1008_b346_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1008_b346();
        write_truth(1);
    }
}

static void run_empty_1008_b354_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1008_b354();
        write_truth(1);
    }
}

static void run_empty_1010_a7b9_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_a7b9();
        write_truth(1);
    }
}

static void run_empty_1010_bdc0_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_bdc0();
        write_truth(1);
    }
}

static void run_empty_1010_bdce_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_bdce();
        write_truth(1);
    }
}

static void run_empty_1010_bddc_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_bddc();
        write_truth(1);
    }
}

static void run_empty_1010_be06_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_be06();
        write_truth(1);
    }
}

static void run_empty_1010_be14_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_be14();
        write_truth(1);
    }
}

static void run_empty_1010_be22_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_be22();
        write_truth(1);
    }
}

static void run_empty_1010_be30_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_be30();
        write_truth(1);
    }
}

static void run_empty_1010_be5a_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_be5a();
        write_truth(1);
    }
}

static void run_empty_1010_be68_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_be68();
        write_truth(1);
    }
}

static void run_empty_1010_be76_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_be76();
        write_truth(1);
    }
}

static void run_empty_1010_be84_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_be84();
        write_truth(1);
    }
}

static void run_empty_1010_be92_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_be92();
        write_truth(1);
    }
}

static void run_empty_1010_bea0_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_bea0();
        write_truth(1);
    }
}

static void run_empty_1010_beff_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_beff();
        write_truth(1);
    }
}

static void run_empty_1010_bf1b_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_bf1b();
        write_truth(1);
    }
}

static void run_empty_1010_bf29_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_bf29();
        write_truth(1);
    }
}

static void run_empty_1010_d77c_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_d77c();
        write_truth(1);
    }
}

static void run_empty_1010_d78a_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_d78a();
        write_truth(1);
    }
}

static void run_empty_1010_d798_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_d798();
        write_truth(1);
    }
}

static void run_empty_1010_d7a6_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_d7a6();
        write_truth(1);
    }
}

static void run_empty_1010_d7b4_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_d7b4();
        write_truth(1);
    }
}

static void run_empty_1010_d7c2_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_d7c2();
        write_truth(1);
    }
}

static void run_empty_1010_d7d0_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_d7d0();
        write_truth(1);
    }
}

static void run_empty_1010_d7de_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_d7de();
        write_truth(1);
    }
}

static void run_empty_1010_d7ec_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_d7ec();
        write_truth(1);
    }
}

static void run_empty_1010_e0c7_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e0c7();
        write_truth(1);
    }
}

static void run_empty_1010_e0d5_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e0d5();
        write_truth(1);
    }
}

static void run_empty_1010_e0e3_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e0e3();
        write_truth(1);
    }
}

static void run_empty_1010_e0f1_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e0f1();
        write_truth(1);
    }
}

static void run_empty_1010_e0ff_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e0ff();
        write_truth(1);
    }
}

static void run_empty_1010_e10d_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e10d();
        write_truth(1);
    }
}

static void run_empty_1010_e11b_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e11b();
        write_truth(1);
    }
}

static void run_empty_1010_e129_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e129();
        write_truth(1);
    }
}

static void run_empty_1010_e137_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e137();
        write_truth(1);
    }
}

static void run_empty_1010_e180_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e180();
        write_truth(1);
    }
}

static void run_empty_1010_e18e_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e18e();
        write_truth(1);
    }
}

static void run_empty_1010_e19c_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e19c();
        write_truth(1);
    }
}

static void run_empty_1010_e1aa_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e1aa();
        write_truth(1);
    }
}

static void run_empty_1010_e1b8_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_e1b8();
        write_truth(1);
    }
}

static void run_empty_1018_410e_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1018_410e();
        write_truth(1);
    }
}

static void run_empty_1020_82b9_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1020_82b9();
        write_truth(1);
    }
}

static void run_empty_1020_9a51_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1020_9a51();
        write_truth(1);
    }
}

static void run_empty_1028_ccea_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1028_ccea();
        write_truth(1);
    }
}

static void run_empty_1038_af70_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1038_af70();
        write_truth(1);
    }
}

static void run_empty_1038_afd4_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1038_afd4();
        write_truth(1);
    }
}

static void run_empty_1038_b26f_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1038_b26f();
        write_truth(1);
    }
}

static void run_empty_1040_7cf7_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1040_7cf7();
        write_truth(1);
    }
}

static void run_empty_1040_7d2d_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1040_7d2d();
        write_truth(1);
    }
}

static void run_empty_1040_7d72_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1040_7d72();
        write_truth(1);
    }
}

static void run_empty_1040_84e9_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1040_84e9();
        write_truth(1);
    }
}

static void run_empty_1040_84f7_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1040_84f7();
        write_truth(1);
    }
}

static void run_empty_1040_8505_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1040_8505();
        write_truth(1);
    }
}

static void run_empty_1048_3a13_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1048_3a13();
        write_truth(1);
    }
}

static void run_empty_1048_3a21_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1048_3a21();
        write_truth(1);
    }
}

static void run_empty_1048_4ee9_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1048_4ee9();
        write_truth(1);
    }
}

static void run_empty_1048_5705_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1048_5705();
        write_truth(1);
    }
}

static void run_empty_1048_5713_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1048_5713();
        write_truth(1);
    }
}

static void run_empty_1048_5721_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1048_5721();
        write_truth(1);
    }
}

static void run_empty_1048_572f_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1048_572f();
        write_truth(1);
    }
}

static void run_empty_1048_5fd7_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1048_5fd7();
        write_truth(1);
    }
}

static void run_empty_1048_772d_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1048_772d();
        write_truth(1);
    }
}

static void run_empty_1048_773b_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1048_773b();
        write_truth(1);
    }
}

static void run_empty_1048_7749_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1048_7749();
        write_truth(1);
    }
}

static void run_empty_1048_d47d_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1048_d47d();
        write_truth(1);
    }
}

static void run_empty_1050_6f21_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1050_6f21();
        write_truth(1);
    }
}

static void run_empty_1060_08c1_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1060_08c1();
        write_truth(1);
    }
}

static void run_empty_1010_bdf8_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_bdf8(numbers[0]);
        write_truth(1);
    }
}

static void run_empty_1010_be3e_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_be3e(numbers[0]);
        write_truth(1);
    }
}

static void run_empty_1040_a184_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1040_a184(numbers[0]);
        write_truth(1);
    }
}

static void run_empty_1010_bf37_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1010_bf37(numbers[0], numbers[1]);
        write_truth(1);
    }
}

static void run_empty_1038_af7e_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1038_af7e(numbers[0], numbers[1]);
        write_truth(1);
    }
}

static void run_empty_1040_7d3b_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        empty_1040_7d3b(numbers[0], numbers[1], numbers[1], numbers[0]);
        write_truth(1);
    }
}

static void run_europe_select_unit_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        europe_select_unit();
        write_truth(1);
    }
}

__attribute__((weak)) unsigned char g_colony_mode;

/* case: the colony screen's mode, then a number not used (16-bit each)
 * answer: one byte of truth, once the routine has come back */
static void run_mode_dispatch_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        g_colony_mode = (unsigned char)numbers[0];
        mode_dispatch();
        write_truth(1);
    }
}

static void run_scale_pair_by_4_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        scale_pair_by_4(numbers[0], numbers[1]);
        write_truth(1);
    }
}

extern void draw_market(int unused);
extern void ColonyWin_DrawButtons(void *colony_screen, int first_unused, int second_unused);

static void run_draw_market_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        draw_market(numbers[0]);
        write_truth(1);
    }
}

static void run_ColonyWin_DrawButtons_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        ColonyWin_DrawButtons(0, numbers[0], numbers[1]);
        write_truth(1);
    }
}

extern void draw_colonists(int unused);

static void run_draw_colonists_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        draw_colonists(numbers[0]);
        write_truth(1);
    }
}

extern void draw_colony_ships(int unused);

static void run_draw_colony_ships_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        draw_colony_ships(numbers[0]);
        write_truth(1);
    }
}

extern void draw_miscellaneous(int unused);

static void run_draw_miscellaneous_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        draw_miscellaneous(numbers[0]);
        write_truth(1);
    }
}

extern void draw_colony_map(int unused);

static void run_draw_colony_map_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        draw_colony_map(numbers[0]);
        write_truth(1);
    }
}

extern void colony_screen(int unused);

static void run_colony_screen_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        colony_screen(numbers[0]);
        write_truth(1);
    }
}

extern void main_screen_refresh(void);

static void run_main_screen_refresh_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        main_screen_refresh();
        write_truth(1);
    }
}

extern void route_draw(void);

static void run_route_draw_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        route_draw();
        write_truth(1);
    }
}

static void run_bottom_box_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        bottom_box(numbers[0]);
        write_truth(1);
    }
}

static void run_move_cursor_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        move_cursor(numbers[0]);
        write_truth(1);
    }
}

static void run_MiniWin_ChangeScale_cases(void)
{
    static MiniWin window;
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        MiniWin_ChangeScale(&window, numbers[0]);
        write_truth(1);
    }
}

const struct oracle_runner placeholders_runners[] = {
    { "empty_1008_1572", run_empty_1008_1572_cases },
    { "empty_1008_4bec", run_empty_1008_4bec_cases },
    { "empty_1008_b346", run_empty_1008_b346_cases },
    { "empty_1008_b354", run_empty_1008_b354_cases },
    { "empty_1010_a7b9", run_empty_1010_a7b9_cases },
    { "empty_1010_bdc0", run_empty_1010_bdc0_cases },
    { "empty_1010_bdce", run_empty_1010_bdce_cases },
    { "empty_1010_bddc", run_empty_1010_bddc_cases },
    { "empty_1010_be06", run_empty_1010_be06_cases },
    { "empty_1010_be14", run_empty_1010_be14_cases },
    { "empty_1010_be22", run_empty_1010_be22_cases },
    { "empty_1010_be30", run_empty_1010_be30_cases },
    { "empty_1010_be5a", run_empty_1010_be5a_cases },
    { "empty_1010_be68", run_empty_1010_be68_cases },
    { "empty_1010_be76", run_empty_1010_be76_cases },
    { "empty_1010_be84", run_empty_1010_be84_cases },
    { "empty_1010_be92", run_empty_1010_be92_cases },
    { "empty_1010_bea0", run_empty_1010_bea0_cases },
    { "empty_1010_beff", run_empty_1010_beff_cases },
    { "empty_1010_bf1b", run_empty_1010_bf1b_cases },
    { "empty_1010_bf29", run_empty_1010_bf29_cases },
    { "empty_1010_d77c", run_empty_1010_d77c_cases },
    { "empty_1010_d78a", run_empty_1010_d78a_cases },
    { "empty_1010_d798", run_empty_1010_d798_cases },
    { "empty_1010_d7a6", run_empty_1010_d7a6_cases },
    { "empty_1010_d7b4", run_empty_1010_d7b4_cases },
    { "empty_1010_d7c2", run_empty_1010_d7c2_cases },
    { "empty_1010_d7d0", run_empty_1010_d7d0_cases },
    { "empty_1010_d7de", run_empty_1010_d7de_cases },
    { "empty_1010_d7ec", run_empty_1010_d7ec_cases },
    { "empty_1010_e0c7", run_empty_1010_e0c7_cases },
    { "empty_1010_e0d5", run_empty_1010_e0d5_cases },
    { "empty_1010_e0e3", run_empty_1010_e0e3_cases },
    { "empty_1010_e0f1", run_empty_1010_e0f1_cases },
    { "empty_1010_e0ff", run_empty_1010_e0ff_cases },
    { "empty_1010_e10d", run_empty_1010_e10d_cases },
    { "empty_1010_e11b", run_empty_1010_e11b_cases },
    { "empty_1010_e129", run_empty_1010_e129_cases },
    { "empty_1010_e137", run_empty_1010_e137_cases },
    { "empty_1010_e180", run_empty_1010_e180_cases },
    { "empty_1010_e18e", run_empty_1010_e18e_cases },
    { "empty_1010_e19c", run_empty_1010_e19c_cases },
    { "empty_1010_e1aa", run_empty_1010_e1aa_cases },
    { "empty_1010_e1b8", run_empty_1010_e1b8_cases },
    { "empty_1018_410e", run_empty_1018_410e_cases },
    { "empty_1020_82b9", run_empty_1020_82b9_cases },
    { "empty_1020_9a51", run_empty_1020_9a51_cases },
    { "empty_1028_ccea", run_empty_1028_ccea_cases },
    { "empty_1038_af70", run_empty_1038_af70_cases },
    { "empty_1038_afd4", run_empty_1038_afd4_cases },
    { "empty_1038_b26f", run_empty_1038_b26f_cases },
    { "empty_1040_7cf7", run_empty_1040_7cf7_cases },
    { "empty_1040_7d2d", run_empty_1040_7d2d_cases },
    { "empty_1040_7d72", run_empty_1040_7d72_cases },
    { "empty_1040_84e9", run_empty_1040_84e9_cases },
    { "empty_1040_84f7", run_empty_1040_84f7_cases },
    { "empty_1040_8505", run_empty_1040_8505_cases },
    { "empty_1048_3a13", run_empty_1048_3a13_cases },
    { "empty_1048_3a21", run_empty_1048_3a21_cases },
    { "empty_1048_4ee9", run_empty_1048_4ee9_cases },
    { "empty_1048_5705", run_empty_1048_5705_cases },
    { "empty_1048_5713", run_empty_1048_5713_cases },
    { "empty_1048_5721", run_empty_1048_5721_cases },
    { "empty_1048_572f", run_empty_1048_572f_cases },
    { "empty_1048_5fd7", run_empty_1048_5fd7_cases },
    { "empty_1048_772d", run_empty_1048_772d_cases },
    { "empty_1048_773b", run_empty_1048_773b_cases },
    { "empty_1048_7749", run_empty_1048_7749_cases },
    { "empty_1048_d47d", run_empty_1048_d47d_cases },
    { "empty_1050_6f21", run_empty_1050_6f21_cases },
    { "empty_1060_08c1", run_empty_1060_08c1_cases },
    { "empty_1010_bdf8", run_empty_1010_bdf8_cases },
    { "empty_1010_be3e", run_empty_1010_be3e_cases },
    { "empty_1040_a184", run_empty_1040_a184_cases },
    { "empty_1010_bf37", run_empty_1010_bf37_cases },
    { "empty_1038_af7e", run_empty_1038_af7e_cases },
    { "empty_1040_7d3b", run_empty_1040_7d3b_cases },
    { "europe_select_unit", run_europe_select_unit_cases },
    { "scale_pair_by_4", run_scale_pair_by_4_cases },
    { "mode_dispatch", run_mode_dispatch_cases },
    { "move_cursor", run_move_cursor_cases },
    { "bottom_box", run_bottom_box_cases },
    { "draw_market", run_draw_market_cases },
    { "ColonyWin_DrawButtons", run_ColonyWin_DrawButtons_cases },
    { "MiniWin_ChangeScale", run_MiniWin_ChangeScale_cases },
    { "draw_colonists", run_draw_colonists_cases },
    { "draw_colony_ships", run_draw_colony_ships_cases },
    { "draw_miscellaneous", run_draw_miscellaneous_cases },
    { "draw_colony_map", run_draw_colony_map_cases },
    { "colony_screen", run_colony_screen_cases },
    { "main_screen_refresh", run_main_screen_refresh_cases },
    { "route_draw", run_route_draw_cases },
};
const unsigned placeholders_runner_count =
    sizeof placeholders_runners / sizeof placeholders_runners[0];
