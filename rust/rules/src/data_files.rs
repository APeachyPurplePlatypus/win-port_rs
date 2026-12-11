//! Opening the game's data files as streams, and asking whether one is there.

use crate::far_pointer::FarPointer;
use crate::file_names::{make_data_path, DataFolder};
use crate::host::Streams;
use crate::text::terminated_text;

/// How long a path the original makes room for.
const PATH_BYTES: usize = 0x84;
const READ_BINARY: &[u8] = b"rb";
const FILE_IS_THERE: i16 = 1;
const FILE_IS_NOT_THERE: i16 = 0;

/// The original's `open_data_file`: opens the data file `name` in `mode`, in the data folder
/// when it is used, and gives its stream, or nowhere when it cannot be opened.
pub fn open_data_file(
    data_folder: &DataFolder,
    streams: &mut impl Streams,
    name: &[u8],
    mode: &[u8],
) -> FarPointer {
    let mut path = [0; PATH_BYTES];
    make_data_path(data_folder, &mut path, name);
    streams.open_stream(terminated_text(&path, 0, "open_data_file"), mode)
}

/// The original's `file_exists`: whether the data file `name` can be opened for reading,
/// closing it again when it can.
pub fn file_exists(data_folder: &DataFolder, streams: &mut impl Streams, name: &[u8]) -> i16 {
    let stream = open_data_file(data_folder, streams, name, READ_BINARY);
    if stream == FarPointer::NONE {
        return FILE_IS_NOT_THERE;
    }
    streams.close_stream(stream);
    FILE_IS_THERE
}
