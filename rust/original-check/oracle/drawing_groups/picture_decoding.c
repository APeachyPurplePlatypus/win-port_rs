/* picture_decoding.c -- oracle runners for the decoder that unpacks a picture's LZW codes into
 * a surface's rows.
 *
 * The original's decoder is assembly; src/asm/asm_lzw_decode.c holds the C that the C port
 * checks against it, and is built here as it stands. Each case carries the picture's codes and
 * the bitmap whole, and each answer is the bitmap written, so every byte the decoder touches
 * is compared. See oracle_support.h.
 */
#include "oracle_support.h"
#include "../../../../src/asm/asm_lzw_decode.c"

#define SOURCE_BYTES 0x6000
#define BITMAP_BYTES 0x3000
#define TABLE_WORDS 0x1000

struct decode_case {
    i16 width;
    i16 height;
    i16 stride;
    i16 code_size;
    i16 first_colour;
};

/* How many blocks of the memory the system lends are lent; resource_system.c keeps them. */
extern unsigned blocks_lent(void);

static unsigned char source[SOURCE_BYTES];
static unsigned char bitmap[BITMAP_BYTES];

static int read_case(struct decode_case *described)
{
    return read_exactly(described, sizeof *described) && read_exactly(source, sizeof source)
           && read_exactly(bitmap, sizeof bitmap);
}

/* case: the picture's width, height, stride, code size and first colour (16-bit each), its
 * codes, the bitmap before
 * answer: why the decoder stopped (16-bit), the bitmap afterwards, the tables afterwards */
static void run_asm_lzw_decode_cases(void)
{
    static u16 tables[3 * TABLE_WORDS];
    struct decode_case described;
    int code;

    while (read_case(&described)) {
        for (code = 0; code < TABLE_WORDS; code++) {
            tables[code] = 0xffff;
            tables[TABLE_WORDS + code] = (u16)(described.first_colour + code);
            tables[2 * TABLE_WORDS + code] = 1;
        }
        write_i16(asm_lzw_decode((intptr_t)source, (intptr_t)bitmap, (intptr_t)tables, described.width,
                                 described.height, described.stride, described.code_size));
        write_exactly(bitmap, sizeof bitmap);
        write_exactly(tables, sizeof tables);
    }
}

/* case: as asm_lzw_decode's
 * answer: what the routine gives (16-bit), the bitmap afterwards, the blocks lent afterwards
 * (16-bit) */
static void run_ms_pic_decompress_cases(void)
{
    struct decode_case described;

    while (read_case(&described)) {
        write_i16(MSPicDecompress(source, (unsigned char)described.first_colour, described.code_size,
                                  described.stride, described.width, described.height, bitmap));
        write_exactly(bitmap, sizeof bitmap);
        write_i16(blocks_lent());
    }
}

const struct oracle_runner picture_decoding_runners[] = {
    { "asm_lzw_decode", run_asm_lzw_decode_cases },
    { "MSPicDecompress", run_ms_pic_decompress_cases },
};
const unsigned picture_decoding_runner_count = sizeof picture_decoding_runners / sizeof picture_decoding_runners[0];
