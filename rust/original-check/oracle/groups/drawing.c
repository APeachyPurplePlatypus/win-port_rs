/* drawing.c -- oracle runners for the sizes of fonts, drawing ports and pictures.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* The shared header does not declare these. */
extern int port_width_1060_65ca(GRPort *port);
extern int port_height_1060_65e3(GRPort *port);

/* case: the font's handle and its height (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_font_cases(int (*measure)(Font *))
{
    i16 numbers[2];
    Font font;

    while (read_exactly(numbers, sizeof numbers)) {
        font.hfont = numbers[0];
        font.height = numbers[1];
        write_i16(measure(&font));
    }
}

/* Everything else in the port holds nothing.
 * case: the port's width and height (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_port_cases(int (*measure)(GRPort *))
{
    i16 numbers[2];
    GRPort port;

    while (read_exactly(numbers, sizeof numbers)) {
        __builtin_memset(&port, 0, sizeof port);
        port.w = numbers[0];
        port.h = numbers[1];
        write_i16(measure(&port));
    }
}

/* Everything else in the picture holds nothing.
 * case: the four edges of the picture's bounds, then of its area (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_sprite_cases(int (*measure)(Sprite *))
{
    i16 edges[8];
    Sprite sprite;

    while (read_exactly(edges, sizeof edges)) {
        __builtin_memset(&sprite, 0, sizeof sprite);
        sprite.bounds.left = edges[0];
        sprite.bounds.top = edges[1];
        sprite.bounds.right = edges[2];
        sprite.bounds.bottom = edges[3];
        sprite.area.left = edges[4];
        sprite.area.top = edges[5];
        sprite.area.right = edges[6];
        sprite.area.bottom = edges[7];
        write_i16(measure(&sprite));
    }
}

static void run_font_height_1010_e73d_cases(void) { run_font_cases(font_height_1010_e73d); }
static void run_font_height_1038_8739_cases(void) { run_font_cases(font_height_1038_8739); }
static void run_font_height_1040_44cf_cases(void) { run_font_cases(font_height_1040_44cf); }
static void run_font_height_1040_a8c4_cases(void) { run_font_cases(font_height_1040_a8c4); }
static void run_font_height_1050_9106_cases(void) { run_font_cases(font_height_1050_9106); }
static void run_font_height_1058_be4f_cases(void) { run_font_cases(font_height_1058_be4f); }
static void run_font_height_1060_695e_cases(void) { run_font_cases(font_height_1060_695e); }
static void run_port_width_1008_d707_cases(void) { run_port_cases(port_width_1008_d707); }
static void run_port_width_1008_daf2_cases(void) { run_port_cases(port_width_1008_daf2); }
static void run_port_width_1010_2a67_cases(void) { run_port_cases(port_width_1010_2a67); }
static void run_port_width_1010_2ba0_cases(void) { run_port_cases(port_width_1010_2ba0); }
static void run_port_width_1010_e3a8_cases(void) { run_port_cases(port_width_1010_e3a8); }
static void run_port_width_1010_ebd4_cases(void) { run_port_cases(port_width_1010_ebd4); }
static void run_port_width_1030_e93a_cases(void) { run_port_cases(port_width_1030_e93a); }
static void run_port_width_1030_eee8_cases(void) { run_port_cases(port_width_1030_eee8); }
static void run_port_width_1040_abae_cases(void) { run_port_cases(port_width_1040_abae); }
static void run_port_width_1048_d4f6_cases(void) { run_port_cases(port_width_1048_d4f6); }
static void run_port_width_1048_d853_cases(void) { run_port_cases(port_width_1048_d853); }
static void run_port_width_1050_8b8a_cases(void) { run_port_cases(port_width_1050_8b8a); }
static void run_port_width_1050_922e_cases(void) { run_port_cases(port_width_1050_922e); }
static void run_port_width_1058_bcfb_cases(void) { run_port_cases(port_width_1058_bcfb); }
static void run_port_width_1058_be8e_cases(void) { run_port_cases(port_width_1058_be8e); }
static void run_port_width_1060_65ca_cases(void) { run_port_cases(port_width_1060_65ca); }
static void run_port_width_1060_6886_cases(void) { run_port_cases(port_width_1060_6886); }
static void run_port_width_1060_86c9_cases(void) { run_port_cases(port_width_1060_86c9); }
static void run_port_width_1060_ab1f_cases(void) { run_port_cases(port_width_1060_ab1f); }
static void run_port_width_1060_aef6_cases(void) { run_port_cases(port_width_1060_aef6); }
static void run_port_width_1068_df51_cases(void) { run_port_cases(port_width_1068_df51); }
static void run_port_width_1068_e517_cases(void) { run_port_cases(port_width_1068_e517); }
static void run_port_height_1008_d720_cases(void) { run_port_cases(port_height_1008_d720); }
static void run_port_height_1008_db11_cases(void) { run_port_cases(port_height_1008_db11); }
static void run_port_height_1010_2a80_cases(void) { run_port_cases(port_height_1010_2a80); }
static void run_port_height_1010_e3c7_cases(void) { run_port_cases(port_height_1010_e3c7); }
static void run_port_height_1010_ebed_cases(void) { run_port_cases(port_height_1010_ebed); }
static void run_port_height_1030_e959_cases(void) { run_port_cases(port_height_1030_e959); }
static void run_port_height_1030_ef01_cases(void) { run_port_cases(port_height_1030_ef01); }
static void run_port_height_1040_abc7_cases(void) { run_port_cases(port_height_1040_abc7); }
static void run_port_height_1048_d7c5_cases(void) { run_port_cases(port_height_1048_d7c5); }
static void run_port_height_1048_d86c_cases(void) { run_port_cases(port_height_1048_d86c); }
static void run_port_height_1050_8ba9_cases(void) { run_port_cases(port_height_1050_8ba9); }
static void run_port_height_1050_9247_cases(void) { run_port_cases(port_height_1050_9247); }
static void run_port_height_1058_bd14_cases(void) { run_port_cases(port_height_1058_bd14); }
static void run_port_height_1058_c045_cases(void) { run_port_cases(port_height_1058_c045); }
static void run_port_height_1060_65e3_cases(void) { run_port_cases(port_height_1060_65e3); }
static void run_port_height_1060_699d_cases(void) { run_port_cases(port_height_1060_699d); }
static void run_port_height_1060_86e2_cases(void) { run_port_cases(port_height_1060_86e2); }
static void run_port_height_1060_ab38_cases(void) { run_port_cases(port_height_1060_ab38); }
static void run_port_height_1060_af15_cases(void) { run_port_cases(port_height_1060_af15); }
static void run_port_height_1068_9886_cases(void) { run_port_cases(port_height_1068_9886); }
static void run_port_height_1068_df70_cases(void) { run_port_cases(port_height_1068_df70); }
static void run_port_height_1068_e530_cases(void) { run_port_cases(port_height_1068_e530); }
static void run_sprite_width_1010_e60f_cases(void) { run_sprite_cases(sprite_width_1010_e60f); }
static void run_sprite_width_1038_86f0_cases(void) { run_sprite_cases(sprite_width_1038_86f0); }
static void run_sprite_width_1048_e0ee_cases(void) { run_sprite_cases(sprite_width_1048_e0ee); }
static void run_sprite_width_1050_83f9_cases(void) { run_sprite_cases(sprite_width_1050_83f9); }
static void run_sprite_width_1058_c203_cases(void) { run_sprite_cases(sprite_width_1058_c203); }
static void run_sprite_width_1060_60c4_cases(void) { run_sprite_cases(sprite_width_1060_60c4); }
static void run_sprite_width_1060_881f_cases(void) { run_sprite_cases(sprite_width_1060_881f); }
static void run_sprite_width_1060_aad9_cases(void) { run_sprite_cases(sprite_width_1060_aad9); }
static void run_sprite_height_1010_e681_cases(void) { run_sprite_cases(sprite_height_1010_e681); }
static void run_sprite_height_1038_8752_cases(void) { run_sprite_cases(sprite_height_1038_8752); }
static void run_sprite_height_1058_c24c_cases(void) { run_sprite_cases(sprite_height_1058_c24c); }
static void run_sprite_height_1060_69bc_cases(void) { run_sprite_cases(sprite_height_1060_69bc); }
static void run_sprite_height_1060_8842_cases(void) { run_sprite_cases(sprite_height_1060_8842); }
static void run_sprite_height_1060_aafc_cases(void) { run_sprite_cases(sprite_height_1060_aafc); }

const struct oracle_runner drawing_runners[] = {
    { "font_height_1010_e73d", run_font_height_1010_e73d_cases },
    { "font_height_1038_8739", run_font_height_1038_8739_cases },
    { "font_height_1040_44cf", run_font_height_1040_44cf_cases },
    { "font_height_1040_a8c4", run_font_height_1040_a8c4_cases },
    { "font_height_1050_9106", run_font_height_1050_9106_cases },
    { "font_height_1058_be4f", run_font_height_1058_be4f_cases },
    { "font_height_1060_695e", run_font_height_1060_695e_cases },
    { "port_width_1008_d707", run_port_width_1008_d707_cases },
    { "port_width_1008_daf2", run_port_width_1008_daf2_cases },
    { "port_width_1010_2a67", run_port_width_1010_2a67_cases },
    { "port_width_1010_2ba0", run_port_width_1010_2ba0_cases },
    { "port_width_1010_e3a8", run_port_width_1010_e3a8_cases },
    { "port_width_1010_ebd4", run_port_width_1010_ebd4_cases },
    { "port_width_1030_e93a", run_port_width_1030_e93a_cases },
    { "port_width_1030_eee8", run_port_width_1030_eee8_cases },
    { "port_width_1040_abae", run_port_width_1040_abae_cases },
    { "port_width_1048_d4f6", run_port_width_1048_d4f6_cases },
    { "port_width_1048_d853", run_port_width_1048_d853_cases },
    { "port_width_1050_8b8a", run_port_width_1050_8b8a_cases },
    { "port_width_1050_922e", run_port_width_1050_922e_cases },
    { "port_width_1058_bcfb", run_port_width_1058_bcfb_cases },
    { "port_width_1058_be8e", run_port_width_1058_be8e_cases },
    { "port_width_1060_65ca", run_port_width_1060_65ca_cases },
    { "port_width_1060_6886", run_port_width_1060_6886_cases },
    { "port_width_1060_86c9", run_port_width_1060_86c9_cases },
    { "port_width_1060_ab1f", run_port_width_1060_ab1f_cases },
    { "port_width_1060_aef6", run_port_width_1060_aef6_cases },
    { "port_width_1068_df51", run_port_width_1068_df51_cases },
    { "port_width_1068_e517", run_port_width_1068_e517_cases },
    { "port_height_1008_d720", run_port_height_1008_d720_cases },
    { "port_height_1008_db11", run_port_height_1008_db11_cases },
    { "port_height_1010_2a80", run_port_height_1010_2a80_cases },
    { "port_height_1010_e3c7", run_port_height_1010_e3c7_cases },
    { "port_height_1010_ebed", run_port_height_1010_ebed_cases },
    { "port_height_1030_e959", run_port_height_1030_e959_cases },
    { "port_height_1030_ef01", run_port_height_1030_ef01_cases },
    { "port_height_1040_abc7", run_port_height_1040_abc7_cases },
    { "port_height_1048_d7c5", run_port_height_1048_d7c5_cases },
    { "port_height_1048_d86c", run_port_height_1048_d86c_cases },
    { "port_height_1050_8ba9", run_port_height_1050_8ba9_cases },
    { "port_height_1050_9247", run_port_height_1050_9247_cases },
    { "port_height_1058_bd14", run_port_height_1058_bd14_cases },
    { "port_height_1058_c045", run_port_height_1058_c045_cases },
    { "port_height_1060_65e3", run_port_height_1060_65e3_cases },
    { "port_height_1060_699d", run_port_height_1060_699d_cases },
    { "port_height_1060_86e2", run_port_height_1060_86e2_cases },
    { "port_height_1060_ab38", run_port_height_1060_ab38_cases },
    { "port_height_1060_af15", run_port_height_1060_af15_cases },
    { "port_height_1068_9886", run_port_height_1068_9886_cases },
    { "port_height_1068_df70", run_port_height_1068_df70_cases },
    { "port_height_1068_e530", run_port_height_1068_e530_cases },
    { "sprite_width_1010_e60f", run_sprite_width_1010_e60f_cases },
    { "sprite_width_1038_86f0", run_sprite_width_1038_86f0_cases },
    { "sprite_width_1048_e0ee", run_sprite_width_1048_e0ee_cases },
    { "sprite_width_1050_83f9", run_sprite_width_1050_83f9_cases },
    { "sprite_width_1058_c203", run_sprite_width_1058_c203_cases },
    { "sprite_width_1060_60c4", run_sprite_width_1060_60c4_cases },
    { "sprite_width_1060_881f", run_sprite_width_1060_881f_cases },
    { "sprite_width_1060_aad9", run_sprite_width_1060_aad9_cases },
    { "sprite_height_1010_e681", run_sprite_height_1010_e681_cases },
    { "sprite_height_1038_8752", run_sprite_height_1038_8752_cases },
    { "sprite_height_1058_c24c", run_sprite_height_1058_c24c_cases },
    { "sprite_height_1060_69bc", run_sprite_height_1060_69bc_cases },
    { "sprite_height_1060_8842", run_sprite_height_1060_8842_cases },
    { "sprite_height_1060_aafc", run_sprite_height_1060_aafc_cases },
};
const unsigned drawing_runner_count = sizeof drawing_runners / sizeof drawing_runners[0];
