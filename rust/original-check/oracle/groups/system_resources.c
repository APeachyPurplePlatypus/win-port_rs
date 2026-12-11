/* system_resources.c -- oracle runners for the game's own ways to the system's resources.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 *
 * The system's resource calls are stood in for: each notes what it was given and answers
 * what the case says. The stand-in for the call that finds a resource by name writes a
 * low line over each space of the name, as the system's own call does, which shows that
 * the routine hands over the caller's own bytes.
 */
#include "oracle_support.h"

#define NAME_BYTES 12
#define KIND_BYTES 4

enum resource_call {
    NO_CALL, GET, FIND, LOCK, UNLOCK, RELEASE, ASK_SIZE, COPY_BYTES, OPEN_FILE, CLOSE_FILE
};

#define MOST_LOGGED_CALLS 8
#define LOGGED_NAME_BYTES 32

/* Every call on the system in order: which, and the resource or the place it was given;
 * then the name and the kind a resource was last looked up under, and how many bytes
 * were last copied. */
static struct {
    unsigned char calls_made;
    unsigned char calls[MOST_LOGGED_CALLS];
    unsigned int given[MOST_LOGGED_CALLS];
    char name[LOGGED_NAME_BYTES];
    char kind[KIND_BYTES];
    unsigned int bytes_copied;
} __attribute__((packed)) call_log;

static void log_call(int call, unsigned int given)
{
    if (call_log.calls_made < MOST_LOGGED_CALLS) {
        call_log.calls[call_log.calls_made] = call;
        call_log.given[call_log.calls_made] = given;
    }
    call_log.calls_made++;
}

/* One call on the system: which, the kind and the number or name it was given, and the
 * resource it was given; what a call is not given is nought. */
static struct {
    unsigned char call;
    char kind[KIND_BYTES];
    i16 number;
    unsigned int resource;
    char name[NAME_BYTES];
    unsigned char calls_made;
} __attribute__((packed)) noted;

static unsigned int system_answer;

/* Texts served by name in place of the case: each a name and then its text, both ended by
 * a zero byte, one after another, and an empty name after the last. */
static const char *served_texts;

/* The text served under `name`, or none; its number, counted from one, in `number`. */
static const char *served_text_named(const unsigned char *name, unsigned int *number)
{
    const char *entry = served_texts;
    unsigned int counted = 1;

    while (*entry != 0) {
        const char *text = entry + __builtin_strlen(entry) + 1;
        if (__builtin_strcmp(entry, (const char *)name) == 0) {
            *number = counted;
            return text;
        }
        entry = text + __builtin_strlen(text) + 1;
        counted++;
    }
    return 0;
}

/* The text served with the number `resource`. */
static const char *served_text_numbered(void *resource)
{
    const char *entry = served_texts;
    unsigned int counted;

    for (counted = 1; counted < (unsigned int)resource; counted++) {
        entry += __builtin_strlen(entry) + 1;
        entry += __builtin_strlen(entry) + 1;
    }
    return entry + __builtin_strlen(entry) + 1;
}

/* For a runner of another group whose routine opens many texts: serves `texts`, laid out
 * as above, until it is called with none. A text found is the resource of its number, held
 * in place where its bytes are, as long as its letters, and copied from there. */
void serve_named_texts(const char *texts)
{
    served_texts = texts;
}

__attribute__((weak)) void *MSGetResource(char *kind, int number)
{
    noted.call = GET;
    __builtin_memcpy(noted.kind, kind, KIND_BYTES);
    noted.number = number;
    noted.calls_made++;
    return (void *)system_answer;
}

__attribute__((weak)) void *MSGetNamedResource(unsigned char *kind, unsigned char *name)
{
    int position;

    if (served_texts != 0) {
        unsigned int number = 0;
        served_text_named(name, &number);
        return (void *)number;
    }
    log_call(FIND, 0);
    __builtin_memcpy(call_log.kind, kind, KIND_BYTES);
    for (position = 0; position < LOGGED_NAME_BYTES - 1 && name[position]; position++)
        call_log.name[position] = name[position];
    noted.call = FIND;
    __builtin_memcpy(noted.kind, kind, KIND_BYTES);
    __builtin_memcpy(noted.name, name, NAME_BYTES);
    for (position = 0; position < NAME_BYTES; position++)
        if (name[position] == ' ')
            name[position] = '_';
    noted.calls_made++;
    return (void *)system_answer;
}

static void note_resource(int call, void *resource)
{
    log_call(call, (unsigned int)resource);
    noted.call = call;
    noted.resource = (unsigned int)resource;
    noted.calls_made++;
}

/* Where a case says so, holding a resource in place answers this. */
static int lock_answer_differs;
static unsigned int lock_answer;

__attribute__((weak)) void *MSLockResource(void *resource)
{
    if (served_texts != 0)
        return (void *)served_text_numbered(resource);
    note_resource(LOCK, resource);
    return (void *)(lock_answer_differs ? lock_answer : system_answer);
}

#define RESOURCE_TEXT_BYTES 64

/* The bytes the resource holds and how many of them it says it has. */
static char resource_text[RESOURCE_TEXT_BYTES];
static unsigned long resource_bytes;

__attribute__((weak)) unsigned long block_size(void *resource)
{
    if (served_texts != 0)
        return __builtin_strlen(served_text_numbered(resource));
    log_call(ASK_SIZE, (unsigned int)resource);
    return resource_bytes;
}

__attribute__((weak)) void MSCopyMem_1068_9424(void *source, void *destination, long count)
{
    if (served_texts != 0) {
        __builtin_memcpy(destination, source, count);
        return;
    }
    log_call(COPY_BYTES, (unsigned int)source);
    call_log.bytes_copied = count;
    __builtin_memcpy(destination, resource_text, count);
}

__attribute__((weak)) void MSUnlockResource(void *resource)
{
    if (served_texts == 0)
        note_resource(UNLOCK, resource);
}

__attribute__((weak)) void MSReleaseResource(void *resource)
{
    if (served_texts == 0)
        note_resource(RELEASE, resource);
}

/* case:   the kind's four letters, a number (16-bit), a name of NAME_BYTES bytes, a
 *         resource and what the system answers (32-bit each)
 * answer: what the routine gives (32-bit, nought where it gives nothing), the name
 *         afterwards, and the call noted */
static struct {
    char kind[KIND_BYTES];
    i16 number;
    char name[NAME_BYTES];
    unsigned int resource;
    unsigned int system_answer;
} __attribute__((packed)) given;

static int read_resource_case(void)
{
    if (!read_exactly(&given, sizeof given))
        return 0;
    __builtin_memset(&noted, 0, sizeof noted);
    system_answer = given.system_answer;
    return 1;
}

static void write_resource_answer(void *result)
{
    unsigned int answer = (unsigned int)result;

    write_exactly(&answer, sizeof answer);
    write_exactly(given.name, sizeof given.name);
    write_exactly(&noted, sizeof noted);
}

#define GET_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_resource_case()) \
            write_resource_answer(routine(given.kind, given.number)); \
    }
#define FIND_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_resource_case()) \
            write_resource_answer(routine((long *)given.kind, given.name)); \
    }
#define LOCK_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_resource_case()) \
            write_resource_answer(routine((void *)given.resource)); \
    }
#define SILENT_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_resource_case()) { \
            routine((void *)given.resource); \
            write_resource_answer(0); \
        } \
    }

GET_RUNNER(MSGetResource_1010_2d16)
GET_RUNNER(MSGetResource_1060_8884)
FIND_RUNNER(resource_find_1040_a976)
FIND_RUNNER(resource_find_1050_8d9c)
LOCK_RUNNER(MSLockResource_1010_2d39)
LOCK_RUNNER(MSLockResource_1040_a99c)
LOCK_RUNNER(MSLockResource_1050_8dc2)
LOCK_RUNNER(MSLockResource_1060_88a7)
SILENT_RUNNER(MSUnlockResource_1010_2d72)
SILENT_RUNNER(MSUnlockResource_1040_a9bc)
SILENT_RUNNER(MSUnlockResource_1050_8e02)
SILENT_RUNNER(MSReleaseResource_1010_2d8e)
SILENT_RUNNER(MSReleaseResource_1040_a9d8)
SILENT_RUNNER(MSReleaseResource_1050_8e1e)

/* Opening a file of resources notes the name's NAME_BYTES bytes; closing one notes its
 * handle as the 16 bits the original's `unsigned` has. */
__attribute__((weak)) unsigned MSOpenResFile(const char *name)
{
    noted.call = OPEN_FILE;
    __builtin_memcpy(noted.name, name, NAME_BYTES);
    noted.calls_made++;
    return system_answer;
}

__attribute__((weak)) void close_resource_dll(unsigned file)
{
    note_resource(CLOSE_FILE, (void *)(unsigned int)(unsigned short)file);
}

/* The original's object: the file's handle. */
struct resource_file {
    i16 handle;
};

extern void make_resource_file(struct resource_file *file, char *name)
    __asm__("_ZN12ResourceFileC1EPc");
extern void unmake_resource_file(struct resource_file *file) __asm__("_ZN12ResourceFileD1Ev");

/* answer: as for the others, what the routine gives being the file's handle afterwards
 *         (16-bit, widened); a file let go of has the case's resource for its handle */
static void run_ResourceFile_ctor_1008_cf5a_cases(void)
{
    struct resource_file file;

    while (read_resource_case()) {
        file.handle = 0x5a5a;
        make_resource_file(&file, given.name);
        write_resource_answer((void *)(unsigned int)(unsigned short)file.handle);
    }
}

static void run_ResourceFile_dtor_1008_cfa3_cases(void)
{
    struct resource_file file;

    while (read_resource_case()) {
        file.handle = (i16)given.resource;
        unmake_resource_file(&file);
        write_resource_answer((void *)(unsigned int)(unsigned short)file.handle);
    }
}

#define READER_BUFFER_BYTES 80
#define LOADED_TEXT_SHOWN 96
#define READ_PLACE_BEFORE 3
#define FIELD_PLACE_BEFORE 2

extern int text_open(void *unused, char *name);

static void write_field_cursor(void)
{
    int is_in_loaded_text = g_text_cursor >= g_text && g_text_cursor < g_text + LOADED_TEXT_SHOWN;

    write_i16(is_in_loaded_text);
    write_i16((int)(g_text_cursor - (is_in_loaded_text ? g_text : g_text_buf)));
}

/* Before each case the loaded text holds the letters of the alphabet over and over, ended
 * at the last byte shown; the line buffer holds "ab,cd"; the next line is read from the
 * fourth byte of the loaded text and the next field from the third byte of the line.
 * The kind texts are looked up under holds the letters the program's data gives it.
 * After the routine fields are read, then a line, then a field.
 * case:   whether there is a name (one byte) and the name, ended by a zero byte, in
 *         LOGGED_NAME_BYTES bytes; the resource the system finds, where it says the bytes
 *         are held, how many bytes the resource says it has (32-bit each); the resource's
 *         RESOURCE_TEXT_BYTES bytes; how many fields are read first (one byte)
 * answer: what the routine gives (16-bit); the calls on the system; the first
 *         LOADED_TEXT_SHOWN bytes of the loaded text; where the next line is read from
 *         (16-bit) and whether the next field is read from the loaded text and where
 *         (16-bit each); the field buffer after each of two fields, the second repeated
 *         where only one is read; the line buffer after a line; where the next line is
 *         read from and the next field; the field buffer after one more field */
static void run_text_open_cases(void)
{
    struct {
        unsigned char has_name;
        char name[LOGGED_NAME_BYTES];
        unsigned int found;
        unsigned int held_at;
        unsigned int bytes;
        char text[RESOURCE_TEXT_BYTES];
        unsigned char fields_first;
    } __attribute__((packed)) open_given;
    int position;
    int field;

    while (read_exactly(&open_given, sizeof open_given)) {
        __builtin_memset(&call_log, 0, sizeof call_log);
        __builtin_memset(&noted, 0, sizeof noted);
        system_answer = open_given.found;
        lock_answer_differs = 1;
        lock_answer = open_given.held_at;
        resource_bytes = open_given.bytes;
        __builtin_memcpy(resource_text, open_given.text, sizeof resource_text);
        for (position = 0; position < LOADED_TEXT_SHOWN; position++)
            g_text[position] = 'a' + position % 26;
        g_text[LOADED_TEXT_SHOWN - 1] = 0;
        __builtin_memset(g_text_buf, 0, READER_BUFFER_BYTES);
        __builtin_memcpy(g_text_buf, "ab,cd", 5);
        __builtin_memset(g_field, 0, READER_BUFFER_BYTES);
        __builtin_memcpy(g_restype_text_open, "TEXT", sizeof g_restype_text_open);
        g_text_read_ptr = g_text + READ_PLACE_BEFORE;
        g_text_cursor = g_text_buf + FIELD_PLACE_BEFORE;

        write_i16(text_open((void *)0x1234, open_given.has_name ? open_given.name : 0));
        lock_answer_differs = 0;
        write_exactly(&call_log, sizeof call_log);
        write_exactly(g_text, LOADED_TEXT_SHOWN);
        write_i16((int)(g_text_read_ptr - g_text));
        write_field_cursor();
        for (field = 0; field < 2; field++) {
            if (field < open_given.fields_first)
                text_item_get();
            write_exactly(g_field, READER_BUFFER_BYTES);
        }
        text_get();
        write_exactly(g_text_buf, READER_BUFFER_BYTES);
        write_i16((int)(g_text_read_ptr - g_text));
        write_field_cursor();
        text_item_get();
        write_exactly(g_field, READER_BUFFER_BYTES);
    }
}

/* load_string_resource and load_string
 * case:   the list's number and the string's (16-bit each); the resource the system finds,
 *         nought for none (32-bit); the list's STRING_LIST_BYTES bytes, which holding the
 *         resource in place gives
 * answer: the STRING_BYTES bytes the string is put in, every one UNTOUCHED_STRING_BYTE
 *         before, though load_string clears the first; the calls logged; the call noted */
#define STRING_LIST_BYTES 64
#define STRING_BYTES 256
#define UNTOUCHED_STRING_BYTE 0x5a

extern void load_string_resource(unsigned char *string, int list, int index);
extern char *load_string(int list, int index);

static struct {
    i16 list;
    i16 index;
    unsigned int found;
    unsigned char list_bytes[STRING_LIST_BYTES];
} __attribute__((packed)) string_given;

static int read_string_case(unsigned char *string)
{
    if (!read_exactly(&string_given, sizeof string_given))
        return 0;
    __builtin_memset(&call_log, 0, sizeof call_log);
    __builtin_memset(&noted, 0, sizeof noted);
    __builtin_memcpy(g_restype_strn, "STRN", sizeof g_restype_strn);
    system_answer = string_given.found;
    lock_answer_differs = 1;
    lock_answer = (unsigned int)string_given.list_bytes;
    __builtin_memset(string, UNTOUCHED_STRING_BYTE, STRING_BYTES);
    return 1;
}

static void write_string_answer(const unsigned char *string)
{
    lock_answer_differs = 0;
    write_exactly(string, STRING_BYTES);
    write_exactly(&call_log, sizeof call_log);
    write_exactly(&noted, sizeof noted);
}

static void run_load_string_resource_cases(void)
{
    static unsigned char string[STRING_BYTES];

    while (read_string_case(string)) {
        load_string_resource(string, string_given.list, string_given.index);
        write_string_answer(string);
    }
}

static void run_load_string_cases(void)
{
    while (read_string_case((unsigned char *)g_strbuf)) {
        load_string(string_given.list, string_given.index);
        write_string_answer((unsigned char *)g_strbuf);
    }
}

/* copy_text_resource
 * case:   the name in LOGGED_NAME_BYTES bytes ended by a zero byte; the resource the system
 *         finds, nought for none (32-bit); how many bytes to copy (16-bit); the text's
 *         RESOURCE_TEXT_BYTES bytes, which holding the resource in place gives
 * answer: what the routine gives (16-bit); the RESOURCE_TEXT_BYTES bytes copied into,
 *         every one UNTOUCHED_STRING_BYTE before; the calls logged; the call noted */
extern int copy_text_resource(char *name, char *into, int count);

/* The routine copies the name into bytes of its own as far as its zero byte, and the
 * system's stand-in notes more of them: what lies past the zero byte is the routine's
 * stack, which is set to nought here. */
static void clear_the_noted_name_past_its_end(void)
{
    int position = 0;

    while (position < NAME_BYTES && noted.name[position] != 0)
        position++;
    for (; position < NAME_BYTES; position++)
        noted.name[position] = 0;
}

static void run_copy_text_resource_cases(void)
{
    struct {
        char name[LOGGED_NAME_BYTES];
        unsigned int found;
        i16 count;
        char text[RESOURCE_TEXT_BYTES];
    } __attribute__((packed)) copy_given;
    static char into[RESOURCE_TEXT_BYTES];

    while (read_exactly(&copy_given, sizeof copy_given)) {
        __builtin_memset(&call_log, 0, sizeof call_log);
        __builtin_memset(&noted, 0, sizeof noted);
        __builtin_memcpy(g_restype_text_copy, "TEXT", sizeof g_restype_text_copy);
        system_answer = copy_given.found;
        lock_answer_differs = 1;
        lock_answer = (unsigned int)copy_given.text;
        __builtin_memset(into, UNTOUCHED_STRING_BYTE, sizeof into);
        write_i16(copy_text_resource(copy_given.name, into, copy_given.count));
        lock_answer_differs = 0;
        clear_the_noted_name_past_its_end();
        write_exactly(into, sizeof into);
        write_exactly(&call_log, sizeof call_log);
        write_exactly(&noted, sizeof noted);
    }
}

#define NAME_SLOTS_BYTES (7 * 80)
#define GREAT_NAME_BYTES 24

extern int text_search(void *unused, char *name, int line);
extern void great(int slot, char *name, int line);
extern void meek(int slot, int takes_first_line);

/* What the two routines below share: before each case the reader is as before a case of
 * text_open, the name slots hold a pattern, and the resource is found and held. */
static struct {
    unsigned char has_name;
    char name[GREAT_NAME_BYTES];
    i16 slot;
    i16 line;
    unsigned int bytes;
    char text[RESOURCE_TEXT_BYTES];
} __attribute__((packed)) lines_given;

static int read_lines_case(void)
{
    int position;

    if (!read_exactly(&lines_given, sizeof lines_given))
        return 0;
    __builtin_memset(&call_log, 0, sizeof call_log);
    __builtin_memset(&noted, 0, sizeof noted);
    system_answer = 0x21;
    lock_answer_differs = 1;
    lock_answer = 0x4000;
    resource_bytes = lines_given.bytes;
    __builtin_memcpy(resource_text, lines_given.text, sizeof resource_text);
    for (position = 0; position < LOADED_TEXT_SHOWN; position++)
        g_text[position] = 'a' + position % 26;
    g_text[LOADED_TEXT_SHOWN - 1] = 0;
    __builtin_memset(g_text_buf, 0, READER_BUFFER_BYTES);
    __builtin_memcpy(g_text_buf, "ab,cd", 5);
    __builtin_memcpy(g_restype_text_open, "TEXT", sizeof g_restype_text_open);
    g_text_read_ptr = g_text + READ_PLACE_BEFORE;
    g_text_cursor = g_text_buf + FIELD_PLACE_BEFORE;
    fill_with_pattern(g_name_slots, NAME_SLOTS_BYTES, 91);
    return 1;
}

static void write_lines_answer(void)
{
    lock_answer_differs = 0;
    write_exactly(&call_log, sizeof call_log);
    write_exactly(g_text_buf, READER_BUFFER_BYTES);
    write_i16((int)(g_text_read_ptr - g_text));
    write_field_cursor();
    write_exactly(g_name_slots, NAME_SLOTS_BYTES);
}

/* case:   whether there is a name (one byte) and the name, ended by a zero byte, in
 *         GREAT_NAME_BYTES bytes; a slot, which text_search does not read, and the line
 *         (16-bit each); how many bytes the resource says it has (32-bit) and its
 *         RESOURCE_TEXT_BYTES bytes
 * answer: what text_search gives (16-bit; great and meek give nothing and nothing is
 *         written for them; meek is given the line as its second number); the calls on the system; the line buffer; where the next line is read from
 *         and whether the next field is read from the loaded text and where (16-bit
 *         each); every byte of the name slots */
static void run_text_search_cases(void)
{
    while (read_lines_case()) {
        write_i16(text_search((void *)0x1234, lines_given.has_name ? lines_given.name : 0,
                              lines_given.line));
        write_lines_answer();
    }
}

static void run_great_cases(void)
{
    while (read_lines_case()) {
        great(lines_given.slot, lines_given.name, lines_given.line);
        write_lines_answer();
    }
}

static void run_meek_cases(void)
{
    while (read_lines_case()) {
        meek(lines_given.slot, lines_given.line);
        write_lines_answer();
    }
}

extern void get_colony_name(int nation, char *out);

#define EUROPEAN_POWERS 4

/* case:   as for text_search: the slot is the nation and the line is how many of its names
 *         are used
 * answer: the READER_BUFFER_BYTES bytes the name is given in, which hold a pattern before;
 *         as for text_search; the field buffer; every byte of the powers' names */
static void run_get_colony_name_cases(void)
{
    char name[READER_BUFFER_BYTES];

    while (read_lines_case()) {
        fill_with_pattern(g_nation_text, EUROPEAN_POWERS * sizeof(NationText), 17);
        g_nation_text[lines_given.slot].colony_names_used = lines_given.line;
        fill_with_pattern(name, sizeof name, 29);
        __builtin_memset(g_field, 0, READER_BUFFER_BYTES);
        get_colony_name(lines_given.slot, name);
        write_exactly(name, sizeof name);
        write_lines_answer();
        write_exactly(g_field, READER_BUFFER_BYTES);
        write_exactly(g_nation_text, EUROPEAN_POWERS * sizeof(NationText));
    }
}

#define POOL_HANDLE 7
#define POOL_BLOCK_BYTES 128
#define POPUP_LABELS 3
#define POPUP_LABEL_SHOWN 16
#define LABEL_BEYOND_COUNT (-1)
#define LABEL_ELSEWHERE (-100)

extern void load_popup_labels(void);

/* load_popup_labels: as a case of text_search, with no name read and the first three lines
 * read into a pool whose block holds three letters and a zero byte over and over: the slot
 * is how many of its bytes are handed out and the line how many texts it holds. Each case
 * starts from the labels the program file holds.
 * answer: as for text_search, without what text_search gives; the number of each label's
 *         text (16-bit each); for each label where it points (16-bit): its place in the
 *         pool's block, LABEL_BEYOND_COUNT at the text for a number past the count,
 *         -2 - k at the program file's k-th label, LABEL_ELSEWHERE anywhere else; then its
 *         first POPUP_LABEL_SHOWN bytes, or noughts where it points elsewhere; the count of
 *         stored texts and how much of the block is handed out (16-bit each); the block */
static void run_load_popup_labels_cases(void)
{
    static char pool_block[POOL_BLOCK_BYTES];
    char *program_labels[POPUP_LABELS];
    int label;
    int position;

    __builtin_memcpy(program_labels, g_popup_label, sizeof program_labels);
    while (read_lines_case()) {
        for (position = 0; position < POOL_BLOCK_BYTES; position++)
            pool_block[position] = position % 4 == 3 ? 0 : 'p';
        memory_by_handle[POOL_HANDLE] = pool_block;
        g_text_pool.handle = POOL_HANDLE;
        g_text_pool.ptr = 0;
        g_text_pool.used = lines_given.slot;
        g_text_pool.size = POOL_BLOCK_BYTES;
        g_text_pool.avail = (u16)(POOL_BLOCK_BYTES - lines_given.slot);
        g_text_count = lines_given.line;
        __builtin_memcpy(g_popup_label, program_labels, sizeof program_labels);
        __builtin_memset(g_popup_label_id, 0, POPUP_LABELS * sizeof g_popup_label_id[0]);
        load_popup_labels();
        write_lines_answer();
        for (label = 0; label < POPUP_LABELS; label++)
            write_i16(g_popup_label_id[label]);
        for (label = 0; label < POPUP_LABELS; label++) {
            char *text = g_popup_label[label];
            char shown[POPUP_LABEL_SHOWN];
            int place = LABEL_ELSEWHERE;

            if (text >= pool_block && text < pool_block + POOL_BLOCK_BYTES)
                place = (int)(text - pool_block);
            else if (text == g_str_null)
                place = LABEL_BEYOND_COUNT;
            for (position = 0; position < POPUP_LABELS; position++)
                if (text == program_labels[position])
                    place = -2 - position;
            __builtin_memset(shown, 0, sizeof shown);
            if (place != LABEL_ELSEWHERE)
                for (position = 0; position < POPUP_LABEL_SHOWN - 1 && text[position] != 0;
                     position++)
                    shown[position] = text[position];
            write_i16(place);
            write_exactly(shown, sizeof shown);
        }
        write_i16(g_text_count);
        write_i16(g_text_pool.used);
        write_exactly(pool_block, sizeof pool_block);
    }
}

/* The labels the program file holds, before any are loaded.
 * case:   one byte, not read
 * answer: each label's first POPUP_LABEL_SHOWN bytes */
static void run_popup_labels_before_loading_cases(void)
{
    unsigned char unread;
    int label;
    int position;

    while (read_exactly(&unread, 1)) {
        for (label = 0; label < POPUP_LABELS; label++) {
            char shown[POPUP_LABEL_SHOWN];

            __builtin_memset(shown, 0, sizeof shown);
            for (position = 0;
                 position < POPUP_LABEL_SHOWN - 1 && g_popup_label[label][position] != 0;
                 position++)
                shown[position] = g_popup_label[label][position];
            write_exactly(shown, sizeof shown);
        }
    }
}

const struct oracle_runner system_resources_runners[] = {
    { "popup_labels_before_loading", run_popup_labels_before_loading_cases },
    { "load_popup_labels", run_load_popup_labels_cases },
    { "get_colony_name", run_get_colony_name_cases },
    { "meek", run_meek_cases },
    { "text_search", run_text_search_cases },
    { "great", run_great_cases },
    { "text_open", run_text_open_cases },
    { "load_string_resource", run_load_string_resource_cases },
    { "load_string", run_load_string_cases },
    { "copy_text_resource", run_copy_text_resource_cases },
    { "ResourceFile_ctor_1008_cf5a", run_ResourceFile_ctor_1008_cf5a_cases },
    { "ResourceFile_dtor_1008_cfa3", run_ResourceFile_dtor_1008_cfa3_cases },
    /* Each module's copy: the C port links one, compiled from the same source as every
     * copy. */
    { "ResourceFile_ctor_1010_281e", run_ResourceFile_ctor_1008_cf5a_cases },
    { "ResourceFile_ctor_1060_8409", run_ResourceFile_ctor_1008_cf5a_cases },
    { "ResourceFile_dtor_1010_2867", run_ResourceFile_dtor_1008_cfa3_cases },
    { "ResourceFile_dtor_1060_8452", run_ResourceFile_dtor_1008_cfa3_cases },
    { "MSGetResource_1010_2d16", run_MSGetResource_1010_2d16_cases },
    { "MSGetResource_1060_8884", run_MSGetResource_1060_8884_cases },
    { "resource_find_1040_a976", run_resource_find_1040_a976_cases },
    { "resource_find_1050_8d9c", run_resource_find_1050_8d9c_cases },
    { "MSLockResource_1010_2d39", run_MSLockResource_1010_2d39_cases },
    { "MSLockResource_1040_a99c", run_MSLockResource_1040_a99c_cases },
    { "MSLockResource_1050_8dc2", run_MSLockResource_1050_8dc2_cases },
    { "MSLockResource_1060_88a7", run_MSLockResource_1060_88a7_cases },
    { "MSUnlockResource_1010_2d72", run_MSUnlockResource_1010_2d72_cases },
    { "MSUnlockResource_1040_a9bc", run_MSUnlockResource_1040_a9bc_cases },
    { "MSUnlockResource_1050_8e02", run_MSUnlockResource_1050_8e02_cases },
    { "MSReleaseResource_1010_2d8e", run_MSReleaseResource_1010_2d8e_cases },
    { "MSReleaseResource_1040_a9d8", run_MSReleaseResource_1040_a9d8_cases },
    { "MSReleaseResource_1050_8e1e", run_MSReleaseResource_1050_8e1e_cases },
};
const unsigned system_resources_runner_count = sizeof system_resources_runners / sizeof system_resources_runners[0];
