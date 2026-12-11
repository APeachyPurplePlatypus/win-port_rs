/* files.c -- oracle runners for the game's calls on the files it reads and writes.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 *
 * The system's file calls are stand-ins that note what they were handed and answer with
 * what the case gives them to answer.
 */
#include "oracle_support.h"

#define NAME_BYTES 16
#define BUFFER_BYTES 16
#define FIRST_BYTE_READ 0xa0

enum file_call { OPEN_FILE = 1, CREATE_FILE, CLOSE_FILE, READ_FILE, WRITE_FILE, SEEK_FILE, FILE_SIZE };

/* case: what the system answers and the offset a routine is given (32-bit each); whether
 *       the file may be written and its handle, and what the system makes of those two
 *       when it opens, makes or closes the file (16-bit each); how many bytes to read or
 *       write (16-bit); the name in NAME_BYTES bytes ended by a zero byte; the bytes to
 *       write */
struct file_case {
    i32 system_answer;
    i32 offset;
    i16 writable;
    i16 handle;
    i16 writable_afterwards;
    i16 handle_afterwards;
    i16 byte_count;
    char name[NAME_BYTES];
    unsigned char bytes[BUFFER_BYTES];
};

/* The one call on the system a routine makes: which, whether it was handed the case's
 * file, how many calls were made in all (one byte each, with a byte left unused), the
 * count and the offset it was handed (32-bit each; nought where it was handed none), the
 * name it was handed, and the first BUFFER_BYTES of the bytes it was handed to write. */
struct noted_file_call {
    unsigned char call;
    unsigned char on_the_file;
    unsigned char calls_made;
    unsigned char unused;
    i32 byte_count;
    i32 offset;
    char name[NAME_BYTES];
    unsigned char bytes[BUFFER_BYTES];
};

static struct file_case given;
static struct noted_file_call noted;
static MSFile file;
static unsigned char buffer[BUFFER_BYTES];

static void note_file_call(enum file_call call, const MSFile *on)
{
    noted.call = call;
    noted.on_the_file = on == &file;
    noted.calls_made++;
}

static void note_name(const char *name)
{
    int position;

    for (position = 0; position < NAME_BYTES - 1 && name[position] != 0; position++)
        noted.name[position] = name[position];
}

static void change_the_file(MSFile *changed)
{
    changed->writable = given.writable_afterwards;
    changed->handle = given.handle_afterwards;
}

__attribute__((weak)) int MSOpenFile(const char *name, MSFile *opened)
{
    note_file_call(OPEN_FILE, opened);
    note_name(name);
    change_the_file(opened);
    return (i16)given.system_answer;
}

__attribute__((weak)) int MSCreateFile(const char *name, MSFile *made)
{
    note_file_call(CREATE_FILE, made);
    note_name(name);
    change_the_file(made);
    return (i16)given.system_answer;
}

__attribute__((weak)) int MSCloseFile(MSFile *closed)
{
    note_file_call(CLOSE_FILE, closed);
    change_the_file(closed);
    return (i16)given.system_answer;
}

/* Reads served from a script in place of the case: the bytes handed out in turn, and the
 * number of the read, counted from nought, that fails. */
static const unsigned char *scripted_bytes;
static int scripted_failing_read;
static int scripted_reads;
static long scripted_position;

static int scripted_failing_read_fills;

static int read_from_script(unsigned char *bytes, long byte_count)
{
    int read_number = scripted_reads++;

    if (read_number == scripted_failing_read && !scripted_failing_read_fills)
        return 0;
    __builtin_memcpy(bytes, scripted_bytes + scripted_position, (unsigned long)byte_count);
    scripted_position += byte_count;
    return read_number != scripted_failing_read;
}

__attribute__((weak)) int MSReadFile(MSFile *read, void *into, long byte_count)
{
    unsigned char *bytes = into;
    long position;

    if (scripted_bytes != 0)
        return read_from_script(bytes, byte_count);
    note_file_call(READ_FILE, read);
    noted.byte_count = byte_count;
    for (position = 0; position < byte_count; position++)
        bytes[position] = (unsigned char)(FIRST_BYTE_READ + position);
    return (i16)given.system_answer;
}

/* Where the bytes of every write are gathered while a runner asks for them, and how many
 * have been written in all, those past the capacity included. */
static unsigned char *collected_bytes;
static long collected_capacity;
static long collected_count;

static void collect_written_bytes(const unsigned char *bytes, long byte_count)
{
    long position;

    for (position = 0; position < byte_count; position++) {
        if (collected_count < collected_capacity)
            collected_bytes[collected_count] = bytes[position];
        collected_count++;
    }
}

__attribute__((weak)) int MSWriteFile(MSFile *written, void *from, long byte_count)
{
    if (collected_bytes != 0)
        collect_written_bytes(from, byte_count);
    note_file_call(WRITE_FILE, written);
    noted.byte_count = byte_count;
    __builtin_memcpy(noted.bytes, from,
                     (unsigned long)(byte_count < BUFFER_BYTES ? byte_count : BUFFER_BYTES));
    return (i16)given.system_answer;
}

__attribute__((weak)) int MSSeekFile(MSFile *moved, long offset)
{
    note_file_call(SEEK_FILE, moved);
    noted.offset = offset;
    return (i16)given.system_answer;
}

__attribute__((weak)) long MSFileSize(MSFile *sized)
{
    note_file_call(FILE_SIZE, sized);
    return given.system_answer;
}

/* For a runner of another group whose routine calls on files: the system answers each
 * call with `answer`, and leaves a file it opens or closes without a handle. */
void answer_file_calls_with(i32 answer)
{
    __builtin_memset(&given, 0, sizeof given);
    given.system_answer = answer;
    __builtin_memset(&noted, 0, sizeof noted);
}

/* For a runner of another group whose routine reads a file in small pieces: serves reads
 * from `bytes` in turn, the read numbered `failing_read` failing, until it is called with no
 * bytes. */
void serve_reads_from(const unsigned char *bytes, int failing_read)
{
    scripted_bytes = bytes;
    scripted_failing_read = failing_read;
    scripted_reads = 0;
    scripted_position = 0;
}

/* For such a runner: whether the read that fails fills the bytes it was handed all the
 * same, as a read that ends early does. */
void fill_the_failing_read(int fills)
{
    scripted_failing_read_fills = fills;
}

/* For a runner of another group whose routine writes a whole file: gathers the bytes of
 * every write into `bytes`, up to `capacity` of them, until it is called with no bytes. */
void collect_writes_into(unsigned char *bytes, long capacity)
{
    collected_bytes = bytes;
    collected_capacity = capacity;
    collected_count = 0;
}

/* For such a runner: how many bytes were written in all. */
long collected_write_count(void)
{
    return collected_count;
}

/* For such a runner: how many reads were asked of the script. */
int scripted_reads_asked(void)
{
    return scripted_reads;
}

/* For such a runner whose routine writes bytes it never set: notes the last write as
 * having been handed the first of `bytes`, which the runner has set those in. */
void note_written_bytes_as(const unsigned char *bytes)
{
    __builtin_memcpy(noted.bytes, bytes, BUFFER_BYTES);
}

/* For such a runner: writes what the calls on files left noted. */
void write_file_calls_noted(void)
{
    write_exactly(&noted, sizeof noted);
}

static int read_file_case(void)
{
    if (!read_exactly(&given, sizeof given))
        return 0;
    __builtin_memset(&noted, 0, sizeof noted);
    fill_with_pattern(&file, sizeof file, 71);
    file.writable = given.writable;
    file.handle = given.handle;
    __builtin_memcpy(buffer, given.bytes, sizeof buffer);
    return 1;
}

/* answer: what the routine gives (32-bit), whether the file may be written and its handle
 *         afterwards (16-bit each), the call on the system, then the routine's buffer */
static void write_file_answer(long result)
{
    i32 given_back = (i32)result;

    write_exactly(&given_back, sizeof given_back);
    write_i16(file.writable);
    write_i16(file.handle);
    write_exactly(&noted, sizeof noted);
    write_exactly(buffer, sizeof buffer);
}

#define FILE_RUNNER(routine, declaration, ...) \
    extern declaration; \
    static void run_##routine##_cases(void) \
    { \
        while (read_file_case()) \
            write_file_answer(routine(__VA_ARGS__)); \
    }

FILE_RUNNER(file_MSOpenFile_1008_d7e3, int file_MSOpenFile_1008_d7e3(void *file, void *name), &file, given.name)
FILE_RUNNER(file_MSCreateFile_1008_d89e, int file_MSCreateFile_1008_d89e(void *file, void *name), &file, given.name)
FILE_RUNNER(file_MSOpenFile_1038_e492, int file_MSOpenFile_1038_e492(MSFile *file, const char *name), &file, given.name)
FILE_RUNNER(file_MSOpenFile_1040_a922, int file_MSOpenFile_1040_a922(MSFile *file, const char *name), &file, given.name)
FILE_RUNNER(file_MSOpenFile_1050_9096, int file_MSOpenFile_1050_9096(MSFile *file, const char *name), &file, given.name)
FILE_RUNNER(MSCreateFile_1040_aa10, int MSCreateFile_1040_aa10(void *file, void *name), &file, given.name)
FILE_RUNNER(file_MSCreateFile_1050_9174, int file_MSCreateFile_1050_9174(void *file, void *name), &file, given.name)
FILE_RUNNER(MSCloseFile_1008_d85e, int MSCloseFile_1008_d85e(void *file), &file)
FILE_RUNNER(MSCloseFile_1038_e4f7, int MSCloseFile_1038_e4f7(void *file), &file)
FILE_RUNNER(MSCloseFile_1040_a956, int MSCloseFile_1040_a956(void *file), &file)
FILE_RUNNER(MSCloseFile_1050_90e6, int MSCloseFile_1050_90e6(void *file), &file)
FILE_RUNNER(MSCloseFile_1068_95b5, int MSCloseFile_1068_95b5(void *file), &file)
FILE_RUNNER(read_file_1040_a84d, int read_file_1040_a84d(MSFile *file, void *buffer, long byte_count), &file, buffer, given.byte_count)
FILE_RUNNER(read_file_1038_e4b8, int read_file_1038_e4b8(MSFile *file, void *buffer, long byte_count), &file, buffer, given.byte_count)
FILE_RUNNER(read_file_1050_90bc, int read_file_1050_90bc(MSFile *file, void *buffer, long byte_count), &file, buffer, given.byte_count)
FILE_RUNNER(save_read_field, int save_read_field(void *file, void *buffer, long byte_count), &file, buffer, given.byte_count)
FILE_RUNNER(write_file_1040_aa36, int write_file_1040_aa36(void *file, void *bytes, long byte_count), &file, buffer, given.byte_count)
FILE_RUNNER(write_file_1050_919a, int write_file_1050_919a(void *file, void *bytes, long byte_count), &file, buffer, given.byte_count)
FILE_RUNNER(save_write_field, int save_write_field(void *file, void *bytes, long byte_count), &file, buffer, given.byte_count)
FILE_RUNNER(MSSeekFile_1040_a877, int MSSeekFile_1040_a877(void *file, long offset), &file, given.offset)
FILE_RUNNER(MSFileSize_1040_aa60, long MSFileSize_1040_aa60(MSFile *file), &file)
FILE_RUNNER(read_byte, char read_byte(void *file), &file)

/* The file's destructor, which only the C++ compiler builds, under the name it gives it.
 * It gives nothing, which is answered as nought. */
extern void close_as_the_file_ceases(MSFile *file) __asm__("_ZN8DiskFileD1Ev");

static void run_DiskFile_dtor_cases(void)
{
    while (read_file_case()) {
        close_as_the_file_ceases(&file);
        write_file_answer(0);
    }
}

const struct oracle_runner files_runners[] = {
    { "read_byte", run_read_byte_cases },
    { "file_MSOpenFile_1008_d7e3", run_file_MSOpenFile_1008_d7e3_cases },
    { "file_MSCreateFile_1008_d89e", run_file_MSCreateFile_1008_d89e_cases },
    { "file_MSOpenFile_1038_e492", run_file_MSOpenFile_1038_e492_cases },
    { "file_MSOpenFile_1040_a922", run_file_MSOpenFile_1040_a922_cases },
    { "file_MSOpenFile_1050_9096", run_file_MSOpenFile_1050_9096_cases },
    { "MSCreateFile_1040_aa10", run_MSCreateFile_1040_aa10_cases },
    { "file_MSCreateFile_1050_9174", run_file_MSCreateFile_1050_9174_cases },
    { "MSCloseFile_1008_d85e", run_MSCloseFile_1008_d85e_cases },
    { "MSCloseFile_1038_e4f7", run_MSCloseFile_1038_e4f7_cases },
    { "MSCloseFile_1040_a956", run_MSCloseFile_1040_a956_cases },
    { "MSCloseFile_1050_90e6", run_MSCloseFile_1050_90e6_cases },
    { "MSCloseFile_1068_95b5", run_MSCloseFile_1068_95b5_cases },
    { "DiskFile_dtor", run_DiskFile_dtor_cases },
    { "read_file_1040_a84d", run_read_file_1040_a84d_cases },
    { "read_file_1038_e4b8", run_read_file_1038_e4b8_cases },
    { "read_file_1050_90bc", run_read_file_1050_90bc_cases },
    { "save_read_field", run_save_read_field_cases },
    { "write_file_1040_aa36", run_write_file_1040_aa36_cases },
    { "write_file_1050_919a", run_write_file_1050_919a_cases },
    { "save_write_field", run_save_write_field_cases },
    { "MSSeekFile_1040_a877", run_MSSeekFile_1040_a877_cases },
    { "MSFileSize_1040_aa60", run_MSFileSize_1040_aa60_cases },
};
const unsigned files_runner_count = sizeof files_runners / sizeof files_runners[0];
