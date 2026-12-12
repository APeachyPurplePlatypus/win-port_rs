//! Reading the resources of a Windows 3.1 program or library (the "NE" format the game's
//! files are in): finding a resource by its kind and its number or name, as the system's
//! `FindResource` did for the original.

use std::fmt;

/// Where the offset of the new-format header is kept in the old-format one.
const NEW_HEADER_OFFSET_PLACE: usize = 0x3c;
/// Where the offset of the resource table is kept in the new-format header.
const RESOURCE_TABLE_OFFSET_PLACE: usize = 0x24;
const OLD_SIGNATURE: &[u8; 2] = b"MZ";
const NEW_SIGNATURE: &[u8; 2] = b"NE";
/// The bit that marks a kind or an identifier as a number rather than an offset to a name.
const NUMBERED: u16 = 0x8000;
/// The kind of the table that maps names of kinds and of resources to numbers.
const NAME_TABLE_KIND: u16 = NUMBERED | 15;
const KIND_ENTRY_BYTES: usize = 8;
const RESOURCE_ENTRY_BYTES: usize = 12;
/// The bytes of a name-table entry before its two names: its length and two numbers.
const NAME_ENTRY_HEADER_BYTES: usize = 6;

/// A file of resources that could not be read, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceLibraryError {
    pub file: String,
    pub problem: String,
}

impl fmt::Display for ResourceLibraryError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(
            formatter,
            "cannot read the resources of {}: {}",
            self.file, self.problem
        )
    }
}

impl std::error::Error for ResourceLibraryError {}

/// What a kind or a resource is known by in the file: a number, or a name.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Label {
    Number(u16),
    Name(Vec<u8>),
}

impl Label {
    fn matches(&self, wanted: &Label) -> bool {
        match (self, wanted) {
            (Label::Number(own), Label::Number(other)) => own == other,
            (Label::Name(own), Label::Name(other)) => own.eq_ignore_ascii_case(other),
            _ => false,
        }
    }
}

#[derive(Clone, Debug)]
struct Resource {
    label: Label,
    start: usize,
    length: usize,
}

#[derive(Clone, Debug)]
struct Kind {
    label: Label,
    resources: Vec<Resource>,
}

/// One entry of a file's name table: a kind's name and a resource's name, and the numbers
/// the file knows them by.
#[derive(Clone, Debug)]
struct NameEntry {
    kind_name: Vec<u8>,
    kind_number: u16,
    resource_name: Vec<u8>,
    resource_number: u16,
}

/// The resources of one program or library, and its bytes.
#[derive(Clone, Debug)]
pub struct ResourceLibrary {
    bytes: Vec<u8>,
    kinds: Vec<Kind>,
    names: Vec<NameEntry>,
}

impl ResourceLibrary {
    /// Reads the resource table of a file's bytes; `file` names it in errors.
    pub fn read(file: &str, bytes: Vec<u8>) -> Result<ResourceLibrary, ResourceLibraryError> {
        let reader = Reader {
            file,
            bytes: &bytes,
        };
        let kinds = reader.kinds()?;
        let names = match kinds
            .iter()
            .find(|kind| kind.label == Label::Number(NAME_TABLE_KIND))
        {
            Some(table) => reader.name_table(table)?,
            None => Vec::new(),
        };
        Ok(ResourceLibrary {
            bytes,
            kinds,
            names,
        })
    }

    /// The bytes of the resource of `kind` numbered `number`, if the file has it.
    pub fn find_numbered(&self, kind: &[u8], number: u16) -> Option<&[u8]> {
        self.find(kind, &Label::Number(number | NUMBERED))
    }

    /// The bytes of the resource of `kind` named `name`, if the file has it.
    pub fn find_named(&self, kind: &[u8], name: &[u8]) -> Option<&[u8]> {
        let numbered = self
            .names
            .iter()
            .find(|entry| {
                entry.kind_name.eq_ignore_ascii_case(kind)
                    && entry.resource_name.eq_ignore_ascii_case(name)
            })
            .map(|entry| Label::Number(entry.resource_number));
        self.find(
            kind,
            &numbered.unwrap_or_else(|| Label::Name(name.to_vec())),
        )
    }

    fn find(&self, kind: &[u8], resource: &Label) -> Option<&[u8]> {
        let kind_label = self.kind_label(kind);
        let found = self
            .kinds
            .iter()
            .filter(|candidate| candidate.label.matches(&kind_label))
            .flat_map(|candidate| &candidate.resources)
            .find(|candidate| candidate.label.matches(resource))?;
        Some(&self.bytes[found.start..found.start + found.length])
    }

    /// The number a kind's name stands for in the name table, or else the name itself.
    fn kind_label(&self, kind: &[u8]) -> Label {
        self.names
            .iter()
            .find(|entry| entry.kind_name.eq_ignore_ascii_case(kind))
            .map_or_else(
                || Label::Name(kind.to_vec()),
                |entry| Label::Number(entry.kind_number),
            )
    }
}

/// Reads the parts of a file's bytes, failing with the file's name and what was wrong.
struct Reader<'a> {
    file: &'a str,
    bytes: &'a [u8],
}

impl Reader<'_> {
    fn error(&self, problem: String) -> ResourceLibraryError {
        ResourceLibraryError {
            file: self.file.to_string(),
            problem,
        }
    }

    fn slice(
        &self,
        start: usize,
        length: usize,
        what: &str,
    ) -> Result<&[u8], ResourceLibraryError> {
        start
            .checked_add(length)
            .and_then(|end| self.bytes.get(start..end))
            .ok_or_else(|| {
                self.error(format!(
                    "{what} at byte {start} runs past the end of its {} bytes",
                    self.bytes.len()
                ))
            })
    }

    fn word(&self, place: usize, what: &str) -> Result<u16, ResourceLibraryError> {
        let bytes = self.slice(place, 2, what)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    fn resource_table_start(&self) -> Result<usize, ResourceLibraryError> {
        if self.slice(0, 2, "the old-format signature")? != OLD_SIGNATURE {
            return Err(self.error("it does not start with the signature MZ".to_string()));
        }
        let new_header =
            self.slice(NEW_HEADER_OFFSET_PLACE, 4, "the new-format header's offset")?;
        let new_header =
            u32::from_le_bytes([new_header[0], new_header[1], new_header[2], new_header[3]])
                as usize;
        if self.slice(new_header, 2, "the new-format signature")? != NEW_SIGNATURE {
            return Err(self.error(format!("it has no signature NE at byte {new_header}")));
        }
        let table = self.word(
            new_header + RESOURCE_TABLE_OFFSET_PLACE,
            "the resource table's offset",
        )?;
        Ok(new_header + usize::from(table))
    }

    fn kinds(&self) -> Result<Vec<Kind>, ResourceLibraryError> {
        let table = self.resource_table_start()?;
        let alignment_shift = self.word(table, "the resource table's alignment")?;
        if alignment_shift >= 16 {
            return Err(self.error(format!(
                "its resources are aligned to 2 to the {alignment_shift}"
            )));
        }
        let mut kinds = Vec::new();
        let mut place = table + 2;
        loop {
            let kind_id = self.word(place, "a kind of resource")?;
            if kind_id == 0 {
                return Ok(kinds);
            }
            let count = self.word(place + 2, "a count of resources")?;
            place += KIND_ENTRY_BYTES;
            let mut resources = Vec::new();
            for _ in 0..count {
                let units_start = self.word(place, "a resource's place")?;
                let units_length = self.word(place + 2, "a resource's length")?;
                let resource_id = self.word(place + 6, "a resource's identifier")?;
                let start = usize::from(units_start) << alignment_shift;
                let length = usize::from(units_length) << alignment_shift;
                self.slice(start, length, "a resource")?;
                resources.push(Resource {
                    label: self.label(table, resource_id)?,
                    start,
                    length,
                });
                place += RESOURCE_ENTRY_BYTES;
            }
            kinds.push(Kind {
                label: self.label(table, kind_id)?,
                resources,
            });
        }
    }

    /// A number with its marking bit, or the name a count byte and the name's letters give
    /// at an offset from the start of the resource table.
    fn label(&self, table: usize, id: u16) -> Result<Label, ResourceLibraryError> {
        if id & NUMBERED != 0 {
            return Ok(Label::Number(id));
        }
        let place = table + usize::from(id);
        let length = self.slice(place, 1, "a name's length")?[0];
        Ok(Label::Name(
            self.slice(place + 1, usize::from(length), "a name")?
                .to_vec(),
        ))
    }

    fn name_table(&self, table: &Kind) -> Result<Vec<NameEntry>, ResourceLibraryError> {
        let mut entries = Vec::new();
        for resource in &table.resources {
            let end = resource.start + resource.length;
            let mut place = resource.start;
            while place + 2 <= end {
                let entry_bytes = usize::from(self.word(place, "a name-table entry's length")?);
                if entry_bytes == 0 {
                    break;
                }
                if entry_bytes < NAME_ENTRY_HEADER_BYTES {
                    return Err(self.error(format!(
                        "a name-table entry at byte {place} is only {entry_bytes} bytes"
                    )));
                }
                let entry = self.slice(place, entry_bytes, "a name-table entry")?;
                let mut names = entry[NAME_ENTRY_HEADER_BYTES..].split(|&byte| byte == 0);
                entries.push(NameEntry {
                    kind_number: u16::from_le_bytes([entry[2], entry[3]]),
                    resource_number: u16::from_le_bytes([entry[4], entry[5]]),
                    kind_name: names.next().unwrap_or_default().to_vec(),
                    resource_name: names.next().unwrap_or_default().to_vec(),
                });
                place += entry_bytes;
            }
        }
        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEW_HEADER: usize = 0x40;
    const TABLE: usize = 0x80;
    const SHIFT: u16 = 4;

    struct TestResource {
        id: u16,
        contents: Vec<u8>,
    }

    struct TestKind {
        label: Label,
        resources: Vec<TestResource>,
    }

    struct TestName {
        kind_name: &'static [u8],
        kind_number: u16,
        resource_name: &'static [u8],
        resource_number: u16,
    }

    fn resource(id: u16, contents: &[u8]) -> TestResource {
        TestResource {
            id: NUMBERED | id,
            contents: contents.to_vec(),
        }
    }

    fn name_table(names: &[TestName]) -> TestKind {
        let mut table = Vec::new();
        for name in names {
            let length =
                NAME_ENTRY_HEADER_BYTES + name.kind_name.len() + name.resource_name.len() + 2;
            table.extend((length as u16).to_le_bytes());
            table.extend(name.kind_number.to_le_bytes());
            table.extend(name.resource_number.to_le_bytes());
            table.extend(name.kind_name);
            table.push(0);
            table.extend(name.resource_name);
            table.push(0);
        }
        table.extend([0, 0]);
        TestKind {
            label: Label::Number(NAME_TABLE_KIND),
            resources: vec![resource(1, &table)],
        }
    }

    fn put_word(bytes: &mut [u8], place: usize, word: u16) {
        bytes[place..place + 2].copy_from_slice(&word.to_le_bytes());
    }

    /// A library of the kinds given: its headers, its resource table with the names of
    /// named kinds after it, and each resource aligned to 2 to the `SHIFT`.
    fn library_bytes(kinds: &[TestKind]) -> Vec<u8> {
        let entries_bytes: usize = kinds
            .iter()
            .map(|kind| KIND_ENTRY_BYTES + RESOURCE_ENTRY_BYTES * kind.resources.len())
            .sum();
        let names_start = 2 + entries_bytes + 2;
        let data_start = (TABLE + names_start + 64).next_multiple_of(1 << SHIFT);
        let mut table = SHIFT.to_le_bytes().to_vec();
        let mut names = Vec::new();
        let mut data = Vec::new();
        for kind in kinds {
            let kind_id = match &kind.label {
                Label::Number(number) => *number,
                Label::Name(name) => {
                    let offset = (names_start + names.len()) as u16;
                    names.push(name.len() as u8);
                    names.extend(name);
                    offset
                }
            };
            table.extend(kind_id.to_le_bytes());
            table.extend((kind.resources.len() as u16).to_le_bytes());
            table.extend([0; 4]);
            for resource in &kind.resources {
                let start = data_start + data.len();
                data.extend(padded(&resource.contents));
                let length = data_start + data.len() - start;
                table.extend(((start >> SHIFT) as u16).to_le_bytes());
                table.extend(((length >> SHIFT) as u16).to_le_bytes());
                table.extend([0; 2]);
                table.extend(resource.id.to_le_bytes());
                table.extend([0; 4]);
            }
        }
        table.extend([0, 0]);
        table.extend(names);

        let mut bytes = vec![0; TABLE];
        bytes[..2].copy_from_slice(OLD_SIGNATURE);
        bytes[NEW_HEADER_OFFSET_PLACE..NEW_HEADER_OFFSET_PLACE + 4]
            .copy_from_slice(&(NEW_HEADER as u32).to_le_bytes());
        bytes[NEW_HEADER..NEW_HEADER + 2].copy_from_slice(NEW_SIGNATURE);
        put_word(
            &mut bytes,
            NEW_HEADER + RESOURCE_TABLE_OFFSET_PLACE,
            (TABLE - NEW_HEADER) as u16,
        );
        bytes.extend(table);
        bytes.resize(data_start, 0);
        bytes.extend(data);
        bytes
    }

    fn padded(contents: &[u8]) -> Vec<u8> {
        let mut padded = contents.to_vec();
        padded.resize(contents.len().next_multiple_of(1 << SHIFT), 0);
        padded
    }

    #[test]
    fn finds_a_numbered_resource_through_the_name_table() {
        let kinds = [
            TestKind {
                label: Label::Number(0xff02),
                resources: vec![resource(5000, b"picture")],
            },
            name_table(&[TestName {
                kind_name: b"SPRT",
                kind_number: 0xff02,
                resource_name: b"",
                resource_number: 5000,
            }]),
        ];
        let library = ResourceLibrary::read("test", library_bytes(&kinds)).unwrap();
        assert_eq!(
            library.find_numbered(b"SPRT", 5000),
            Some(&padded(b"picture")[..])
        );
        assert_eq!(
            library.find_numbered(b"sprt", 5000),
            Some(&padded(b"picture")[..])
        );
        assert_eq!(library.find_numbered(b"SPRT", 5001), None);
        assert_eq!(library.find_numbered(b"TEXT", 5000), None);
    }

    #[test]
    fn finds_a_named_resource_through_the_name_table() {
        let text = |resource_name, resource_number| TestName {
            kind_name: b"TEXT",
            kind_number: 0xff01,
            resource_name,
            resource_number,
        };
        let kinds = [
            TestKind {
                label: Label::Number(0xff01),
                resources: vec![resource(1, b"one"), resource(2, b"two")],
            },
            name_table(&[
                text(b"ABANDON", NUMBERED | 1),
                text(b"ACCEPT", NUMBERED | 2),
            ]),
        ];
        let library = ResourceLibrary::read("test", library_bytes(&kinds)).unwrap();
        assert_eq!(
            library.find_named(b"TEXT", b"ACCEPT"),
            Some(&padded(b"two")[..])
        );
        assert_eq!(
            library.find_named(b"TEXT", b"abandon"),
            Some(&padded(b"one")[..])
        );
        assert_eq!(library.find_named(b"TEXT", b"REFUSE"), None);
    }

    #[test]
    fn finds_a_kind_by_its_own_name_without_a_name_table() {
        let kinds = [TestKind {
            label: Label::Name(b"CVPC".to_vec()),
            resources: vec![resource(7, b"seven")],
        }];
        let library = ResourceLibrary::read("test", library_bytes(&kinds)).unwrap();
        assert_eq!(
            library.find_numbered(b"CVPC", 7),
            Some(&padded(b"seven")[..])
        );
        assert_eq!(library.find_numbered(b"CVPC", 8), None);
    }

    #[test]
    fn refuses_a_file_that_is_not_a_windows_program() {
        let error =
            ResourceLibrary::read("plain", b"plain text, not a program".to_vec()).unwrap_err();
        assert_eq!(error.file, "plain");
        assert!(error.problem.contains("MZ"), "{error}");
    }

    #[test]
    fn refuses_a_resource_past_the_end_of_the_file() {
        let kinds = [TestKind {
            label: Label::Number(0xff02),
            resources: vec![resource(1, b"picture")],
        }];
        let mut bytes = library_bytes(&kinds);
        bytes.truncate(bytes.len() - 1);
        let error = ResourceLibrary::read("short", bytes).unwrap_err();
        assert!(error.problem.contains("runs past the end"), "{error}");
    }
}
