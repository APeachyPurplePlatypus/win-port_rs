//! Reads the resource libraries of an installed copy of the game, from the folder named by
//! `COLONIZATION_GAME_DIR`. Without it, these tests check nothing: the game's files are never
//! part of this repository.

use std::path::PathBuf;

use colonization_host::resource_library::ResourceLibrary;

const GAME_FOLDER_VARIABLE: &str = "COLONIZATION_GAME_DIR";
const DATA_LIBRARIES: [&str; 9] = [
    "COLDATA0.DLL",
    "COLDATA1.DLL",
    "COLDATA2.DLL",
    "COLDATA3.DLL",
    "COLDATA4.DLL",
    "COLDATA5.DLL",
    "COLDATA6.DLL",
    "COLDATA7.DLL",
    "COLDATA8.DLL",
];
const TEXT_LIBRARY: &str = "COLTEXT0.DLL";
/// The bytes of a picture's resource before its rows: the hot spot, the bounds, the area,
/// the key and the size of the rows.
const PICTURE_HEADER_BYTES: usize = 25;

fn game_folder() -> Option<PathBuf> {
    std::env::var_os(GAME_FOLDER_VARIABLE).map(PathBuf::from)
}

fn library(folder: &std::path::Path, name: &str) -> ResourceLibrary {
    let path = folder.join(name);
    let bytes = std::fs::read(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    ResourceLibrary::read(name, bytes).unwrap_or_else(|error| panic!("{error}"))
}

fn word_at(bytes: &[u8], place: usize) -> i16 {
    i16::from_le_bytes([bytes[place], bytes[place + 1]])
}

#[test]
fn every_picture_of_the_first_data_library_is_as_long_as_its_header_says() {
    let Some(folder) = game_folder() else {
        return;
    };
    let data = library(&folder, DATA_LIBRARIES[0]);
    let mut pictures = 0;
    for number in 0..=u16::MAX >> 1 {
        let Some(picture) = data.find_numbered(b"SPRT", number) else {
            continue;
        };
        let rows_size = u32::from_le_bytes(picture[21..25].try_into().unwrap()) as usize;
        assert!(
            PICTURE_HEADER_BYTES + rows_size <= picture.len(),
            "picture {number} says its rows take {rows_size} bytes of {}",
            picture.len()
        );
        let area_height = word_at(picture, 18) - word_at(picture, 14);
        assert!(
            area_height >= 0,
            "picture {number} has an area {area_height} tall"
        );
        pictures += 1;
    }
    assert!(pictures > 0, "{} has no pictures", DATA_LIBRARIES[0]);
}

#[test]
fn every_data_library_reads() {
    let Some(folder) = game_folder() else {
        return;
    };
    for name in DATA_LIBRARIES.into_iter().chain([TEXT_LIBRARY]) {
        library(&folder, name);
    }
}

#[test]
fn the_text_library_finds_texts_by_name() {
    let Some(folder) = game_folder() else {
        return;
    };
    let texts = library(&folder, TEXT_LIBRARY);
    assert!(texts.find_named(b"TEXT", b"ABANDON").is_some());
    assert!(texts.find_named(b"TEXT", b"NO SUCH TEXT").is_none());
}
