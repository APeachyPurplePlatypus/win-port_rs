//! Opening the game's data files as streams, compared with the original routines.

use colonization_rules::data_files::{file_exists, open_data_file};
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::file_names::{DataFolder, DATA_FOLDER_BYTES};
use colonization_rules::host::Streams;
use original_check::assert_matches_original;

/// Match `oracle/groups/data_files.c`.
const PART_BYTES: usize = 8;
const MODE_BYTES: usize = 4;
const NOTED_PATH_BYTES: usize = 24;

const FILE_NAMES: [&[u8]; 4] = [b"", b"a", b"Pal.Pcx", b"x\\y.b"];
const FOLDERS: [&[u8]; 3] = [b"d", b"Dat\\", b"a.b"];
const STREAMS: [FarPointer; 3] = [FarPointer::NONE, FarPointer(0x1234_5678), FarPointer(1)];
const MODES: [&[u8]; 3] = [b"rb", b"w", b"r+b"];

/// The calls on streams as the oracle's stand-ins note them.
#[derive(Default)]
struct NotingStreams {
    stream_to_give: FarPointer,
    streams_opened: u8,
    streams_closed: u8,
    path: Vec<u8>,
    mode: Vec<u8>,
    last_closed: FarPointer,
}

impl Streams for NotingStreams {
    fn open_stream(&mut self, path: &[u8], mode: &[u8]) -> FarPointer {
        self.streams_opened += 1;
        self.path = path.to_vec();
        self.mode = mode.to_vec();
        self.stream_to_give
    }

    fn close_stream(&mut self, stream: FarPointer) -> i16 {
        self.streams_closed += 1;
        self.last_closed = stream;
        0
    }
}

impl NotingStreams {
    fn calls_noted(&self) -> Vec<u8> {
        let mut bytes = vec![self.streams_opened, self.streams_closed];
        bytes.extend(text_in(&self.path, NOTED_PATH_BYTES));
        bytes.extend(text_in(&self.mode, MODE_BYTES));
        bytes.extend(self.last_closed.0.to_le_bytes());
        bytes
    }
}

/// A text cut to fit `byte_count` bytes with the zero byte that ends it, and zero bytes
/// after it.
fn text_in(text: &[u8], byte_count: usize) -> Vec<u8> {
    let mut bytes = vec![0; byte_count];
    let kept = text.len().min(byte_count - 1);
    bytes[..kept].copy_from_slice(&text[..kept]);
    bytes
}

/// A data folder, used or not, of one of the cases' folders, and the file's name; each with
/// a zero byte after its text.
struct DataFileCase {
    data_folder: DataFolder,
    file_name: [u8; PART_BYTES],
    stream: FarPointer,
}

impl DataFileCase {
    fn case_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![u8::from(self.data_folder.is_used)];
        bytes.extend(&self.data_folder.name[..PART_BYTES]);
        bytes.extend(self.file_name);
        bytes.extend(self.stream.0.to_le_bytes());
        bytes
    }

    fn streams(&self) -> NotingStreams {
        NotingStreams {
            stream_to_give: self.stream,
            ..NotingStreams::default()
        }
    }
}

/// Every name, folder, use of the folder and stream given.
fn data_file_cases() -> Vec<DataFileCase> {
    let mut cases = Vec::new();
    for file_name in FILE_NAMES {
        for folder in FOLDERS {
            for is_used in [false, true] {
                for stream in STREAMS {
                    let mut name = [0; DATA_FOLDER_BYTES];
                    name[..folder.len()].copy_from_slice(folder);
                    cases.push(DataFileCase {
                        data_folder: DataFolder { is_used, name },
                        file_name: text_in(file_name, PART_BYTES).try_into().unwrap(),
                        stream,
                    });
                }
            }
        }
    }
    cases
}

/// Each case in each mode.
#[test]
fn open_data_file_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in data_file_cases() {
        for mode in MODES {
            oracle_input.extend(case.case_bytes());
            oracle_input.extend(text_in(mode, MODE_BYTES));
            let mut streams = case.streams();
            let stream = open_data_file(&case.data_folder, &mut streams, &case.file_name, mode);
            ported_results.extend(streams.calls_noted());
            ported_results.extend(stream.0.to_le_bytes());
        }
    }
    assert_matches_original("open_data_file", &oracle_input, &ported_results);
}

#[test]
fn file_exists_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in data_file_cases() {
        oracle_input.extend(case.case_bytes());
        let mut streams = case.streams();
        let answer = file_exists(&case.data_folder, &mut streams, &case.file_name);
        ported_results.extend(streams.calls_noted());
        ported_results.extend(answer.to_le_bytes());
    }
    assert_matches_original("file_exists", &oracle_input, &ported_results);
}
