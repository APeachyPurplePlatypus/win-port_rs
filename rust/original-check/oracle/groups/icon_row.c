/* icon_row.c -- oracle runners for the routines that lay a row of pictures out and find a point
 * in one.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"

/* What the routine reports through a pointer it does not write through. */
#define LEFT_UNSET 0x5a5a

/* The pictures drawn in rows, which the oracle's globals lack. */
__attribute__((weak)) Sprite g_icon_sprites[0x84];

extern int InIconRow(int pic, int a, int n, int x, int y, int span, int span2, int style, int px,
                     int py);
extern int ComputeIconRow(int pic, int n, int m, int *px, int y, int span, int span2, int *out,
                          int *shift, int style);

/* case: the picture's number, the left and right edge of its drawn area, how many are
 *       shown and counted, where the row starts across and down, the span, the wider
 *       span, the style, whether the room left is asked for (16-bit each)
 * answer: the step, where the row starts across afterwards, the halvings and the room
 *         left (16-bit each; LEFT_UNSET for what the routine does not report) */
struct icon_row_case {
    i16 picture, area_left, area_right, shown, counted, x, y, span, wider_span, style;
    i16 wants_room_left;
};

static void run_ComputeIconRow_cases(void)
{
    struct icon_row_case row;

    while (read_exactly(&row, sizeof row)) {
        Sprite *picture = &g_icon_sprites[row.picture];
        Sprite kept = *picture;
        int x = row.x;
        int room_left = LEFT_UNSET;
        int halvings = LEFT_UNSET;
        int step;

        fill_with_pattern(picture, sizeof *picture, 41);
        picture->area.left = row.area_left;
        picture->area.right = row.area_right;
        step = ComputeIconRow(row.picture, row.shown, row.counted, &x, row.y, row.span,
                              row.wider_span, row.wants_room_left ? &room_left : 0, &halvings,
                              row.style);
        write_i16(step);
        write_i16(x);
        write_i16(halvings);
        write_i16(room_left);
        *picture = kept;
    }
}

/* case: the picture's number, the four edges of its drawn area, how many are shown and
 *       counted, where the row starts across and down, the span, the wider span, the
 *       style, the point across and down (16-bit each)
 * answer: what the routine gives (16-bit) */
struct icon_point_case {
    i16 picture, area[4], shown, counted, x, y, span, wider_span, style, point_x, point_y;
};

static void run_InIconRow_cases(void)
{
    struct icon_point_case row;

    while (read_exactly(&row, sizeof row)) {
        Sprite *picture = &g_icon_sprites[row.picture];
        Sprite kept = *picture;

        fill_with_pattern(picture, sizeof *picture, 42);
        picture->area.left = row.area[0];
        picture->area.top = row.area[1];
        picture->area.right = row.area[2];
        picture->area.bottom = row.area[3];
        write_i16(InIconRow(row.picture, row.shown, row.counted, row.x, row.y, row.span,
                            row.wider_span, row.style, row.point_x, row.point_y));
        *picture = kept;
    }
}

const struct oracle_runner icon_row_runners[] = {
    { "InIconRow", run_InIconRow_cases },
    { "ComputeIconRow", run_ComputeIconRow_cases },
};
const unsigned icon_row_runner_count = sizeof icon_row_runners / sizeof icon_row_runners[0];
