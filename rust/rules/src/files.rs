//! The game's calls on the files it reads and writes, under each of the names the
//! original has for them.

use crate::game::Game;
use crate::host::FileSystem;

/// A file as the game holds it: how it is open. The system's own record of the file,
/// which follows these in the original, stays with the host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiskFile {
    /// Not nought for a file that may be written.
    pub writable: i16,
    /// The file's handle in the system; nought for a file that is not open.
    pub handle: i16,
}

/// The original's `file_MSOpenFile_1008_d7e3`: opens a file that exists, and gives whether
/// that worked.
pub fn file_msopen_file_1008_d7e3(
    files: &mut impl FileSystem,
    file: &mut DiskFile,
    name: &[u8],
) -> i16 {
    files.open_file(name, file)
}

/// The original's `file_MSOpenFile_1038_e492`: opens a file that exists, and gives whether
/// that worked.
pub fn file_msopen_file_1038_e492(
    files: &mut impl FileSystem,
    file: &mut DiskFile,
    name: &[u8],
) -> i16 {
    files.open_file(name, file)
}

/// The original's `file_MSOpenFile_1040_a922`: opens a file that exists, and gives whether
/// that worked.
pub fn file_msopen_file_1040_a922(
    files: &mut impl FileSystem,
    file: &mut DiskFile,
    name: &[u8],
) -> i16 {
    files.open_file(name, file)
}

/// The original's `file_MSOpenFile_1050_9096`: opens a file that exists, and gives whether
/// that worked.
pub fn file_msopen_file_1050_9096(
    files: &mut impl FileSystem,
    file: &mut DiskFile,
    name: &[u8],
) -> i16 {
    files.open_file(name, file)
}

/// The original's `file_MSCreateFile_1008_d89e`: makes a new, empty file, and gives whether
/// that worked.
pub fn file_mscreate_file_1008_d89e(
    files: &mut impl FileSystem,
    file: &mut DiskFile,
    name: &[u8],
) -> i16 {
    files.create_file(name, file)
}

/// The original's `MSCreateFile_1040_aa10`: makes a new, empty file, and gives whether that
/// worked.
pub fn mscreate_file_1040_aa10(
    files: &mut impl FileSystem,
    file: &mut DiskFile,
    name: &[u8],
) -> i16 {
    files.create_file(name, file)
}

/// The original's `file_MSCreateFile_1050_9174`: makes a new, empty file, and gives whether
/// that worked.
pub fn file_mscreate_file_1050_9174(
    files: &mut impl FileSystem,
    file: &mut DiskFile,
    name: &[u8],
) -> i16 {
    files.create_file(name, file)
}

/// The original's `MSCloseFile_1008_d85e`: closes a file, and gives whether that worked.
pub fn msclose_file_1008_d85e(files: &mut impl FileSystem, file: &mut DiskFile) -> i16 {
    files.close_file(file)
}

/// The original's `MSCloseFile_1038_e4f7`: closes a file, and gives whether that worked.
pub fn msclose_file_1038_e4f7(files: &mut impl FileSystem, file: &mut DiskFile) -> i16 {
    files.close_file(file)
}

/// The original's `MSCloseFile_1040_a956`: closes a file, and gives whether that worked.
pub fn msclose_file_1040_a956(files: &mut impl FileSystem, file: &mut DiskFile) -> i16 {
    files.close_file(file)
}

/// The original's `MSCloseFile_1050_90e6`: closes a file, and gives whether that worked.
pub fn msclose_file_1050_90e6(files: &mut impl FileSystem, file: &mut DiskFile) -> i16 {
    files.close_file(file)
}

/// The original's `MSCloseFile_1068_95b5`: closes a file, and gives whether that worked.
pub fn msclose_file_1068_95b5(files: &mut impl FileSystem, file: &mut DiskFile) -> i16 {
    files.close_file(file)
}

/// The original's `DiskFile_dtor`: closes a file as it ceases to be, whether or not it
/// was closed before.
pub fn disk_file_dtor(files: &mut impl FileSystem, file: &mut DiskFile) {
    msclose_file_1068_95b5(files, file);
}

/// The original's `read_file_1040_a84d`: fills a buffer from a file, and gives whether that
/// worked. The original is handed the buffer and how many bytes of it to fill.
pub fn read_file_1040_a84d(files: &mut impl FileSystem, file: &DiskFile, buffer: &mut [u8]) -> i16 {
    files.read_file(file, buffer)
}

/// The original's `read_file_1038_e4b8`: fills a buffer from a file, and gives whether that
/// worked. The original is handed the buffer and how many bytes of it to fill.
pub fn read_file_1038_e4b8(files: &mut impl FileSystem, file: &DiskFile, buffer: &mut [u8]) -> i16 {
    files.read_file(file, buffer)
}

/// The original's `read_file_1050_90bc`: fills a buffer from a file, and gives whether that
/// worked. The original is handed the buffer and how many bytes of it to fill.
pub fn read_file_1050_90bc(files: &mut impl FileSystem, file: &DiskFile, buffer: &mut [u8]) -> i16 {
    files.read_file(file, buffer)
}

/// The original's `save_read_field`: fills a buffer from a file, and gives whether that
/// worked. The original is handed the buffer and how many bytes of it to fill.
pub fn save_read_field(files: &mut impl FileSystem, file: &DiskFile, buffer: &mut [u8]) -> i16 {
    files.read_file(file, buffer)
}

/// The original's `write_file_1040_aa36`: puts bytes in a file, and gives whether that worked.
/// The original is handed the bytes and how many of them to put.
pub fn write_file_1040_aa36(files: &mut impl FileSystem, file: &DiskFile, bytes: &[u8]) -> i16 {
    files.write_file(file, bytes)
}

/// The original's `write_file_1050_919a`: puts bytes in a file, and gives whether that worked.
/// The original is handed the bytes and how many of them to put.
pub fn write_file_1050_919a(files: &mut impl FileSystem, file: &DiskFile, bytes: &[u8]) -> i16 {
    files.write_file(file, bytes)
}

/// The original's `save_write_field`: puts bytes in a file, and gives whether that worked. The
/// original is handed the bytes and how many of them to put.
pub fn save_write_field(files: &mut impl FileSystem, file: &DiskFile, bytes: &[u8]) -> i16 {
    files.write_file(file, bytes)
}

/// The original's `MSSeekFile_1040_a877`: moves where a file is at, forwards or back, and
/// gives whether that worked.
pub fn msseek_file_1040_a877(files: &mut impl FileSystem, file: &DiskFile, offset: i32) -> i16 {
    files.seek_file(file, offset)
}

/// The original's `MSFileSize_1040_aa60`: how many bytes a file has.
pub fn msfile_size_1040_aa60(files: &mut impl FileSystem, file: &DiskFile) -> i32 {
    files.file_size(file)
}

/// How far `read_byte` moves the file on after its byte.
const MOVE_AFTER_BYTE: i32 = 0xffff;

/// The original's `read_byte`: reads one byte of a file and gives it, as a signed number.
pub fn read_byte(files: &mut impl FileSystem, file: &DiskFile) -> i8 {
    let mut byte = [0];
    read_file_1040_a84d(files, file, &mut byte);
    // BUG(1995) B66: the file is moved on by 65,535 bytes, not back by one.
    msseek_file_1040_a877(files, file, MOVE_AFTER_BYTE);
    byte[0] as i8
}

const LOG_FILE_WAS_NOT_OPEN: i16 = 0;

/// The original's `close_log_file`: forgets which step of loading a map failed. The log
/// file it would close is never open.
pub fn close_log_file(game: &mut Game) -> i16 {
    game.map_load_error = 0;
    LOG_FILE_WAS_NOT_OPEN
}
