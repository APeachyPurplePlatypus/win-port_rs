/* screen_area.c -- oracle runners for the routines that measure an area of the screen.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layout is written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* The shared header does not declare these. */
extern int rect_height_1008_d5ee(RECT *area);
extern int rect_height_1010_2ec7(RECT *area);
extern int rect_height_1010_ed8b(RECT *area);
extern int rect_height_1020_b03e(RECT *area);
extern int rect_height_1030_e9b2(RECT *area);
extern int rect_height_1038_8986(RECT *area);
extern int rect_height_1038_dfdc(RECT *area);
extern int rect_height_1040_aa80(RECT *area);
extern int rect_height_1048_d6ba(RECT *area);
extern int rect_height_1048_dae9(RECT *area);
extern int rect_height_1050_832b(RECT *area);
extern int rect_height_1058_bd4c(RECT *area);
extern int rect_height_1060_63d4(RECT *area);
extern int rect_height_1060_8b0b(RECT *area);
extern int rect_height_1060_aeaf(RECT *area);
extern int rect_width_1008_d5cf(RECT *area);
extern int rect_width_1010_2ea8(RECT *area);
extern int rect_width_1010_ed6c(RECT *area);
extern int rect_width_1020_b01f(RECT *area);
extern int rect_width_1030_e4e5(RECT *area);
extern int rect_width_1038_8967(RECT *area);
extern int rect_width_1038_dfbd(RECT *area);
extern int rect_width_1040_44e8(RECT *area);
extern int rect_width_1040_a903(RECT *area);
extern int rect_width_1048_d69b(RECT *area);
extern int rect_width_1048_daca(RECT *area);
extern int rect_width_1050_830c(RECT *area);
extern int rect_width_1058_bd2d(RECT *area);
extern int rect_width_1060_63b5(RECT *area);
extern int rect_width_1060_8865(RECT *area);
extern int rect_width_1060_ae90(RECT *area);

/* case: the area's left, top, right and bottom edges (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_area_cases(int (*measure)(RECT *))
{
    i16 edges[4];
    RECT area;

    while (read_exactly(edges, sizeof edges)) {
        area.left = edges[0];
        area.top = edges[1];
        area.right = edges[2];
        area.bottom = edges[3];
        write_i16(measure(&area));
    }
}

static void run_rect_height_1008_d5ee_cases(void) { run_area_cases(rect_height_1008_d5ee); }
static void run_rect_height_1010_2ec7_cases(void) { run_area_cases(rect_height_1010_2ec7); }
static void run_rect_height_1010_ed8b_cases(void) { run_area_cases(rect_height_1010_ed8b); }
static void run_rect_height_1020_b03e_cases(void) { run_area_cases(rect_height_1020_b03e); }
static void run_rect_height_1030_e9b2_cases(void) { run_area_cases(rect_height_1030_e9b2); }
static void run_rect_height_1038_8986_cases(void) { run_area_cases(rect_height_1038_8986); }
static void run_rect_height_1038_dfdc_cases(void) { run_area_cases(rect_height_1038_dfdc); }
static void run_rect_height_1040_aa80_cases(void) { run_area_cases(rect_height_1040_aa80); }
static void run_rect_height_1048_d6ba_cases(void) { run_area_cases(rect_height_1048_d6ba); }
static void run_rect_height_1048_dae9_cases(void) { run_area_cases(rect_height_1048_dae9); }
static void run_rect_height_1050_832b_cases(void) { run_area_cases(rect_height_1050_832b); }
static void run_rect_height_1058_bd4c_cases(void) { run_area_cases(rect_height_1058_bd4c); }
static void run_rect_height_1060_63d4_cases(void) { run_area_cases(rect_height_1060_63d4); }
static void run_rect_height_1060_8b0b_cases(void) { run_area_cases(rect_height_1060_8b0b); }
static void run_rect_height_1060_aeaf_cases(void) { run_area_cases(rect_height_1060_aeaf); }
static void run_rect_width_1008_d5cf_cases(void) { run_area_cases(rect_width_1008_d5cf); }
static void run_rect_width_1010_2ea8_cases(void) { run_area_cases(rect_width_1010_2ea8); }
static void run_rect_width_1010_ed6c_cases(void) { run_area_cases(rect_width_1010_ed6c); }
static void run_rect_width_1020_b01f_cases(void) { run_area_cases(rect_width_1020_b01f); }
static void run_rect_width_1030_e4e5_cases(void) { run_area_cases(rect_width_1030_e4e5); }
static void run_rect_width_1038_8967_cases(void) { run_area_cases(rect_width_1038_8967); }
static void run_rect_width_1038_dfbd_cases(void) { run_area_cases(rect_width_1038_dfbd); }
static void run_rect_width_1040_44e8_cases(void) { run_area_cases(rect_width_1040_44e8); }
static void run_rect_width_1040_a903_cases(void) { run_area_cases(rect_width_1040_a903); }
static void run_rect_width_1048_d69b_cases(void) { run_area_cases(rect_width_1048_d69b); }
static void run_rect_width_1048_daca_cases(void) { run_area_cases(rect_width_1048_daca); }
static void run_rect_width_1050_830c_cases(void) { run_area_cases(rect_width_1050_830c); }
static void run_rect_width_1058_bd2d_cases(void) { run_area_cases(rect_width_1058_bd2d); }
static void run_rect_width_1060_63b5_cases(void) { run_area_cases(rect_width_1060_63b5); }
static void run_rect_width_1060_8865_cases(void) { run_area_cases(rect_width_1060_8865); }
static void run_rect_width_1060_ae90_cases(void) { run_area_cases(rect_width_1060_ae90); }

#define PICTURE_BYTES 32

/* These take the picture, or the thing, that the area starts.
 * case and answer: as for the routines that take the area */
static void run_bounds_cases(int (*measure)(void *))
{
    union {
        unsigned char picture[PICTURE_BYTES];
        i16 edges[4];
    } given;

    __builtin_memset(&given, 0, sizeof given);
    while (read_exactly(given.edges, sizeof given.edges))
        write_i16(measure(&given));
}

static int rect_width_1010_2b62_of(void *picture) { return rect_width_1010_2b62(picture); }
static void run_rect_width_1010_2b62_cases(void) { run_bounds_cases(rect_width_1010_2b62_of); }
static int rect_width_1020_ace9_of(void *picture) { return rect_width_1020_ace9(picture); }
static void run_rect_width_1020_ace9_cases(void) { run_bounds_cases(rect_width_1020_ace9_of); }
static int rect_width_1038_87fa_of(void *picture) { return rect_width_1038_87fa(picture); }
static void run_rect_width_1038_87fa_cases(void) { run_bounds_cases(rect_width_1038_87fa_of); }
static int rect_width_1050_841c_of(void *picture) { return rect_width_1050_841c(picture); }
static void run_rect_width_1050_841c_cases(void) { run_bounds_cases(rect_width_1050_841c_of); }
extern int rect_width_1060_88e7(void *bounds);
static void run_rect_width_1060_88e7_cases(void) { run_bounds_cases(rect_width_1060_88e7); }
static int rect_height_1010_2b81_of(void *picture) { return rect_height_1010_2b81(picture); }
static void run_rect_height_1010_2b81_cases(void) { run_bounds_cases(rect_height_1010_2b81_of); }
static int rect_height_1020_ad08_of(void *picture) { return rect_height_1020_ad08(picture); }
static void run_rect_height_1020_ad08_cases(void) { run_bounds_cases(rect_height_1020_ad08_of); }
static int rect_height_1050_83da_of(void *picture) { return rect_height_1050_83da(picture); }
static void run_rect_height_1050_83da_cases(void) { run_bounds_cases(rect_height_1050_83da_of); }
extern int rect_height_1060_8906(void *bounds);
static void run_rect_height_1060_8906_cases(void) { run_bounds_cases(rect_height_1060_8906); }

extern int rect_is_empty(RECT *area);

/* case: the area's four edges (16-bit each)
 * answer: the routine's result (one byte) */
static void run_rect_is_empty_cases(void)
{
    i16 edges[4];
    RECT area;

    while (read_exactly(edges, sizeof edges)) {
        area.left = edges[0];
        area.top = edges[1];
        area.right = edges[2];
        area.bottom = edges[3];
        write_truth(rect_is_empty(&area));
    }
}

#define NOT_STORED 0x5a5a

/* case: the hold (16-bit)
 * answer: the box's column, row, width and height (16-bit each) */
static void run_cargo_box_cases(void (*place)(int, int *, int *, int *, int *))
{
    i16 hold;
    int x;
    int y;
    int width;
    int height;

    while (read_exactly(&hold, sizeof hold)) {
        x = y = width = height = NOT_STORED;
        place(hold, &x, &y, &width, &height);
        write_i16(x);
        write_i16(y);
        write_i16(width);
        write_i16(height);
    }
}

static void run_compute_colony_cargo_box_cases(void)
{
    run_cargo_box_cases(compute_colony_cargo_box);
}

static void run_compute_europe_cargo_box_cases(void)
{
    run_cargo_box_cases(compute_europe_cargo_box);
}

/* case: the point's x and y (16-bit each)
 * answer: one byte of truth */
static void run_point_cases(int (*holds)(int, int))
{
    i16 point[2];

    while (read_exactly(point, sizeof point))
        write_truth(holds(point[0], point[1]));
}

static void run_inUnitsBox_cases(void) { run_point_cases(inUnitsBox); }
static void run_inCargoBox_cases(void) { run_point_cases(inCargoBox); }
static void run_inMarketBox_cases(void) { run_point_cases(inMarketBox); }
static void run_inInboundBox_cases(void) { run_point_cases(inInboundBox); }
static void run_inOutboundBox_cases(void) { run_point_cases(inOutboundBox); }

/* case: the point's x and y (16-bit each)
 * answer: the part of the screen the routine names (16-bit) */
static void run_named_part_cases(int (*area_of)(int, int))
{
    i16 point[2];

    while (read_exactly(point, sizeof point))
        write_i16(area_of(point[0], point[1]));
}

static void run_EuropeMouseArea_cases(void) { run_named_part_cases(EuropeMouseArea); }
static void run_ColonyMouseArea_cases(void) { run_named_part_cases(ColonyMouseArea); }

/* europe_area_hit_region: given nothing; each byte of the input asks once.
 * answer: the part of the screen the routine names (16-bit) */
extern int europe_area_hit_region(void);
static void run_europe_area_hit_region_cases(void)
{
    char ask;

    while (read_exactly(&ask, 1))
        write_i16(europe_area_hit_region());
}

const struct oracle_runner screen_area_runners[] = {
    { "europe_area_hit_region", run_europe_area_hit_region_cases },
    { "EuropeMouseArea", run_EuropeMouseArea_cases },
    { "ColonyMouseArea", run_ColonyMouseArea_cases },
    { "inUnitsBox", run_inUnitsBox_cases },
    { "inCargoBox", run_inCargoBox_cases },
    { "inMarketBox", run_inMarketBox_cases },
    { "inInboundBox", run_inInboundBox_cases },
    { "inOutboundBox", run_inOutboundBox_cases },
    { "compute_colony_cargo_box", run_compute_colony_cargo_box_cases },
    { "compute_europe_cargo_box", run_compute_europe_cargo_box_cases },
    { "rect_width_1010_2b62", run_rect_width_1010_2b62_cases },
    { "rect_width_1020_ace9", run_rect_width_1020_ace9_cases },
    { "rect_width_1038_87fa", run_rect_width_1038_87fa_cases },
    { "rect_width_1050_841c", run_rect_width_1050_841c_cases },
    { "rect_width_1060_88e7", run_rect_width_1060_88e7_cases },
    { "rect_height_1010_2b81", run_rect_height_1010_2b81_cases },
    { "rect_height_1020_ad08", run_rect_height_1020_ad08_cases },
    { "rect_height_1050_83da", run_rect_height_1050_83da_cases },
    { "rect_height_1060_8906", run_rect_height_1060_8906_cases },
    { "rect_is_empty", run_rect_is_empty_cases },
    { "rect_height_1008_d5ee", run_rect_height_1008_d5ee_cases },
    { "rect_height_1010_2ec7", run_rect_height_1010_2ec7_cases },
    { "rect_height_1010_ed8b", run_rect_height_1010_ed8b_cases },
    { "rect_height_1020_b03e", run_rect_height_1020_b03e_cases },
    { "rect_height_1030_e9b2", run_rect_height_1030_e9b2_cases },
    { "rect_height_1038_8986", run_rect_height_1038_8986_cases },
    { "rect_height_1038_dfdc", run_rect_height_1038_dfdc_cases },
    { "rect_height_1040_aa80", run_rect_height_1040_aa80_cases },
    { "rect_height_1048_d6ba", run_rect_height_1048_d6ba_cases },
    { "rect_height_1048_dae9", run_rect_height_1048_dae9_cases },
    { "rect_height_1050_832b", run_rect_height_1050_832b_cases },
    { "rect_height_1058_bd4c", run_rect_height_1058_bd4c_cases },
    { "rect_height_1060_63d4", run_rect_height_1060_63d4_cases },
    { "rect_height_1060_8b0b", run_rect_height_1060_8b0b_cases },
    { "rect_height_1060_aeaf", run_rect_height_1060_aeaf_cases },
    { "rect_width_1008_d5cf", run_rect_width_1008_d5cf_cases },
    { "rect_width_1010_2ea8", run_rect_width_1010_2ea8_cases },
    { "rect_width_1010_ed6c", run_rect_width_1010_ed6c_cases },
    { "rect_width_1020_b01f", run_rect_width_1020_b01f_cases },
    { "rect_width_1030_e4e5", run_rect_width_1030_e4e5_cases },
    { "rect_width_1038_8967", run_rect_width_1038_8967_cases },
    { "rect_width_1038_dfbd", run_rect_width_1038_dfbd_cases },
    { "rect_width_1040_44e8", run_rect_width_1040_44e8_cases },
    { "rect_width_1040_a903", run_rect_width_1040_a903_cases },
    { "rect_width_1048_d69b", run_rect_width_1048_d69b_cases },
    { "rect_width_1048_daca", run_rect_width_1048_daca_cases },
    { "rect_width_1050_830c", run_rect_width_1050_830c_cases },
    { "rect_width_1058_bd2d", run_rect_width_1058_bd2d_cases },
    { "rect_width_1060_63b5", run_rect_width_1060_63b5_cases },
    { "rect_width_1060_8865", run_rect_width_1060_8865_cases },
    { "rect_width_1060_ae90", run_rect_width_1060_ae90_cases },
};
const unsigned screen_area_runner_count =
    sizeof screen_area_runners / sizeof screen_area_runners[0];
