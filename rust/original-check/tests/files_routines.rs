//! The game's calls on the files it reads and writes reach the system as in the original:
//! the same call, on the same file, with the same values.
//!
//! Left out: counts of bytes to read or write below nought or past the buffer handed
//! over. The port is handed the bytes themselves, which carry their own count.

use colonization_rules::files::*;
use colonization_rules::host::FileSystem;
use original_check::assert_matches_original;

/// Matches `oracle/groups/files.c`.
const NAME_BYTES: usize = 16;
const BUFFER_BYTES: usize = 16;
const FIRST_BYTE_READ: u8 = 0xa0;

#[derive(Clone, Copy)]
enum FileCall {
    Open = 1,
    Create,
    Close,
    Read,
    Write,
    Seek,
    Size,
}

/// What a case gives a routine and the system.
#[derive(Clone, Copy)]
struct Given {
    system_answer: i32,
    offset: i32,
    file: DiskFile,
    file_afterwards: DiskFile,
    byte_count: usize,
    name: &'static [u8],
    bytes: [u8; BUFFER_BYTES],
}

/// A system that notes the one call made on it and answers with what the case gives.
struct NotingFiles {
    given: Given,
    call: u8,
    calls_made: u8,
    byte_count: i32,
    offset: i32,
    name: [u8; NAME_BYTES],
    bytes: [u8; BUFFER_BYTES],
}

impl NotingFiles {
    fn note(&mut self, call: FileCall) {
        self.call = call as u8;
        self.calls_made += 1;
    }

    fn note_name(&mut self, name: &[u8]) {
        self.name[..name.len()].copy_from_slice(name);
    }
}

impl FileSystem for NotingFiles {
    fn open_file(&mut self, name: &[u8], file: &mut DiskFile) -> i16 {
        self.note(FileCall::Open);
        self.note_name(name);
        *file = self.given.file_afterwards;
        self.given.system_answer as i16
    }

    fn create_file(&mut self, name: &[u8], file: &mut DiskFile) -> i16 {
        self.note(FileCall::Create);
        self.note_name(name);
        *file = self.given.file_afterwards;
        self.given.system_answer as i16
    }

    fn close_file(&mut self, file: &mut DiskFile) -> i16 {
        self.note(FileCall::Close);
        *file = self.given.file_afterwards;
        self.given.system_answer as i16
    }

    fn read_file(&mut self, _file: &DiskFile, buffer: &mut [u8]) -> i16 {
        self.note(FileCall::Read);
        self.byte_count = buffer.len() as i32;
        for (position, byte) in buffer.iter_mut().enumerate() {
            *byte = FIRST_BYTE_READ + position as u8;
        }
        self.given.system_answer as i16
    }

    fn write_file(&mut self, _file: &DiskFile, bytes: &[u8]) -> i16 {
        self.note(FileCall::Write);
        self.byte_count = bytes.len() as i32;
        self.bytes[..bytes.len()].copy_from_slice(bytes);
        self.given.system_answer as i16
    }

    fn seek_file(&mut self, _file: &DiskFile, offset: i32) -> i16 {
        self.note(FileCall::Seek);
        self.offset = offset;
        self.given.system_answer as i16
    }

    fn file_size(&mut self, _file: &DiskFile) -> i32 {
        self.note(FileCall::Size);
        self.given.system_answer
    }

    fn read_text_line(&mut self, _file: &DiskFile, _line: &mut [u8], _most: i16) -> i16 {
        unreachable!("no routine checked here reads a line of text")
    }
}

/// What a routine is handed: the system, the file, the buffer and the case.
type Call = fn(&mut NotingFiles, &mut DiskFile, &mut [u8; BUFFER_BYTES], &Given) -> i32;

/// Answers with a high half, which all but the size lose, and both signs.
const ANSWERS: [i32; 5] = [0, 1, -1, 0x0001_8000, 0x7ffe_0001];
const OFFSETS: [i32; 4] = [0, 0x1af4, -2, 0x0012_0000];
const FILES: [DiskFile; 3] = [
    DiskFile {
        writable: 0,
        handle: 0,
    },
    DiskFile {
        writable: 1,
        handle: 5,
    },
    DiskFile {
        writable: -1,
        handle: -3,
    },
];
const BYTE_COUNTS: [usize; 4] = [0, 1, 7, BUFFER_BYTES];
const NAMES: [&[u8]; 3] = [b"", b"COLONY00.SAV", b"fifteen letters"];

fn every_case() -> Vec<Given> {
    let mut cases = Vec::new();
    for (variant, system_answer) in ANSWERS.into_iter().enumerate() {
        for file in FILES {
            for byte_count in BYTE_COUNTS {
                let mut bytes = [0; BUFFER_BYTES];
                for (position, byte) in bytes.iter_mut().enumerate() {
                    *byte = (position * 7 + variant + 1) as u8;
                }
                cases.push(Given {
                    system_answer,
                    offset: OFFSETS[(variant + byte_count) % OFFSETS.len()],
                    file,
                    file_afterwards: FILES[(variant + byte_count + 1) % FILES.len()],
                    byte_count,
                    name: NAMES[(variant + byte_count) % NAMES.len()],
                    bytes,
                });
            }
        }
    }
    cases
}

fn extend_with_case(bytes: &mut Vec<u8>, given: &Given) {
    bytes.extend(given.system_answer.to_le_bytes());
    bytes.extend(given.offset.to_le_bytes());
    for number in [
        given.file.writable,
        given.file.handle,
        given.file_afterwards.writable,
        given.file_afterwards.handle,
        given.byte_count as i16,
    ] {
        bytes.extend(number.to_le_bytes());
    }
    let mut name = [0; NAME_BYTES];
    name[..given.name.len()].copy_from_slice(given.name);
    bytes.extend(name);
    bytes.extend(given.bytes);
    bytes.extend([0; 2]);
}

fn assert_call_matches(routine: &str, call: Call) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for given in every_case() {
        extend_with_case(&mut oracle_input, &given);
        let mut files = NotingFiles {
            given,
            call: 0,
            calls_made: 0,
            byte_count: 0,
            offset: 0,
            name: [0; NAME_BYTES],
            bytes: [0; BUFFER_BYTES],
        };
        let mut file = given.file;
        let mut buffer = given.bytes;
        let result = call(&mut files, &mut file, &mut buffer, &given);
        ported_results.extend(result.to_le_bytes());
        ported_results.extend(file.writable.to_le_bytes());
        ported_results.extend(file.handle.to_le_bytes());
        ported_results.extend([files.call, 1, files.calls_made, 0]);
        ported_results.extend(files.byte_count.to_le_bytes());
        ported_results.extend(files.offset.to_le_bytes());
        ported_results.extend(files.name);
        ported_results.extend(files.bytes);
        ported_results.extend(buffer);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

const CALLS: [(&str, Call); 22] = [
    ("file_MSOpenFile_1008_d7e3", |files, file, _, given| {
        i32::from(file_msopen_file_1008_d7e3(files, file, given.name))
    }),
    ("file_MSCreateFile_1008_d89e", |files, file, _, given| {
        i32::from(file_mscreate_file_1008_d89e(files, file, given.name))
    }),
    ("file_MSOpenFile_1038_e492", |files, file, _, given| {
        i32::from(file_msopen_file_1038_e492(files, file, given.name))
    }),
    ("file_MSOpenFile_1040_a922", |files, file, _, given| {
        i32::from(file_msopen_file_1040_a922(files, file, given.name))
    }),
    ("file_MSOpenFile_1050_9096", |files, file, _, given| {
        i32::from(file_msopen_file_1050_9096(files, file, given.name))
    }),
    ("MSCreateFile_1040_aa10", |files, file, _, given| {
        i32::from(mscreate_file_1040_aa10(files, file, given.name))
    }),
    ("file_MSCreateFile_1050_9174", |files, file, _, given| {
        i32::from(file_mscreate_file_1050_9174(files, file, given.name))
    }),
    ("MSCloseFile_1008_d85e", |files, file, _, _| {
        i32::from(msclose_file_1008_d85e(files, file))
    }),
    ("MSCloseFile_1038_e4f7", |files, file, _, _| {
        i32::from(msclose_file_1038_e4f7(files, file))
    }),
    ("MSCloseFile_1040_a956", |files, file, _, _| {
        i32::from(msclose_file_1040_a956(files, file))
    }),
    ("MSCloseFile_1050_90e6", |files, file, _, _| {
        i32::from(msclose_file_1050_90e6(files, file))
    }),
    ("MSCloseFile_1068_95b5", |files, file, _, _| {
        i32::from(msclose_file_1068_95b5(files, file))
    }),
    ("DiskFile_dtor", |files, file, _, _| {
        disk_file_dtor(files, file);
        0
    }),
    ("read_file_1040_a84d", |files, file, buffer, given| {
        i32::from(read_file_1040_a84d(
            files,
            file,
            &mut buffer[..given.byte_count],
        ))
    }),
    ("read_file_1038_e4b8", |files, file, buffer, given| {
        i32::from(read_file_1038_e4b8(
            files,
            file,
            &mut buffer[..given.byte_count],
        ))
    }),
    ("read_file_1050_90bc", |files, file, buffer, given| {
        i32::from(read_file_1050_90bc(
            files,
            file,
            &mut buffer[..given.byte_count],
        ))
    }),
    ("save_read_field", |files, file, buffer, given| {
        i32::from(save_read_field(
            files,
            file,
            &mut buffer[..given.byte_count],
        ))
    }),
    ("write_file_1040_aa36", |files, file, buffer, given| {
        i32::from(write_file_1040_aa36(
            files,
            file,
            &buffer[..given.byte_count],
        ))
    }),
    ("write_file_1050_919a", |files, file, buffer, given| {
        i32::from(write_file_1050_919a(
            files,
            file,
            &buffer[..given.byte_count],
        ))
    }),
    ("save_write_field", |files, file, buffer, given| {
        i32::from(save_write_field(files, file, &buffer[..given.byte_count]))
    }),
    ("MSSeekFile_1040_a877", |files, file, _, given| {
        i32::from(msseek_file_1040_a877(files, file, given.offset))
    }),
    ("MSFileSize_1040_aa60", |files, file, _, _| {
        msfile_size_1040_aa60(files, file)
    }),
];

#[test]
fn each_call_on_the_files_matches_the_original() {
    for (routine, call) in CALLS {
        assert_call_matches(routine, call);
    }
}

/// The byte is read and the file then moved on, so the system's last call is the move.
#[test]
fn read_byte_matches_the_original() {
    assert_call_matches("read_byte", |files, file, _, _| {
        i32::from(read_byte(files, file))
    });
}
