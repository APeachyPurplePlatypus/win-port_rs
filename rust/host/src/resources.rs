//! The original's routines over the resources the system keeps for the game: finding a
//! resource in the game's program or in one of the libraries of resources it opened,
//! loading it into memory, and opening and closing those libraries.

use colonization_rules::far_pointer::FarPointer;

use crate::memory::Memory;
use crate::resource_library::ResourceLibrary;

/// The characters of a resource's name that the system cannot look up, each written over
/// with an underscore first.
const CHARACTERS_NAMES_CANNOT_HOLD: &[u8] = b" .'";
const NAME_STAND_IN: u8 = b'_';

/// Loads a library of resources by the name the game asks for, as the system loaded a
/// library from the game's folder; none where there is no such library.
pub trait LibraryFiles {
    fn load(&mut self, name: &[u8]) -> Option<ResourceLibrary>;
}

/// A library of resources the game opened, and the handle it was given for it.
#[derive(Debug)]
struct OpenLibrary {
    handle: u16,
    library: ResourceLibrary,
}

/// The game's own program, whose resources are searched first, and the libraries of
/// resources it opened, searched in the order they were opened.
#[derive(Debug)]
pub struct ResourceSystem {
    program: ResourceLibrary,
    libraries: Vec<OpenLibrary>,
    last_handle: u16,
}

impl ResourceSystem {
    /// The resources of the game's program, with no library open.
    pub fn new(program: ResourceLibrary) -> Self {
        ResourceSystem {
            program,
            libraries: Vec::new(),
            last_handle: 0,
        }
    }

    /// The handles of the open libraries, in the order they are searched.
    pub fn open_libraries(&self) -> Vec<u16> {
        self.libraries.iter().map(|open| open.handle).collect()
    }

    /// The first resource `find` finds, in the program and then in each open library.
    fn search<'a>(
        &'a self,
        find: impl Fn(&'a ResourceLibrary) -> Option<&'a [u8]>,
    ) -> Option<&'a [u8]> {
        let libraries = self.libraries.iter().map(|open| &open.library);
        std::iter::once(&self.program)
            .chain(libraries)
            .find_map(find)
    }
}

/// Loads a resource's bytes into a block of memory, and gives the block; none for none.
fn load(found: Option<&[u8]>, memory: &mut Memory) -> FarPointer {
    let Some(bytes) = found else {
        return FarPointer::NONE;
    };
    let block = memory.allocate(bytes.len());
    memory
        .bytes_mut(block, "LoadResource")
        .copy_from_slice(bytes);
    block
}

/// The original's `MSGetResource`: the resource of `kind` numbered `number`, from the
/// program or else the first open library that has it, loaded; none where none has it.
pub fn msget_resource(
    resources: &ResourceSystem,
    memory: &mut Memory,
    kind: &[u8; 4],
    number: i16,
) -> FarPointer {
    let number = number as u16;
    load(
        resources.search(|library| library.find_numbered(kind, number)),
        memory,
    )
}

/// The original's `MSGetNamedResource`: the resource of `kind` with a name, loaded, as
/// `MSGetResource` finds it. The name runs to its first zero byte, and its spaces, full
/// stops and apostrophes are first written over with underscores in the caller's bytes.
pub fn msget_named_resource(
    resources: &ResourceSystem,
    memory: &mut Memory,
    kind: &[u8; 4],
    name: &mut [u8],
) -> FarPointer {
    let length = name
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(name.len());
    let name = &mut name[..length];
    for character in name.iter_mut() {
        if CHARACTERS_NAMES_CANNOT_HOLD.contains(character) {
            *character = NAME_STAND_IN;
        }
    }
    let name = &*name;
    load(
        resources.search(|library| library.find_named(kind, name)),
        memory,
    )
}

/// The original's `MSLockResource`: where a loaded resource's bytes are.
pub fn mslock_resource(resource: FarPointer) -> FarPointer {
    resource
}

/// The original's `MSUnlockResource`: lets a loaded resource move again. Memory here never
/// moves, so nothing changes.
pub fn msunlock_resource(_resource: FarPointer) {}

/// The original's `MSReleaseResource`: gives a loaded resource's memory back.
pub fn msrelease_resource(memory: &mut Memory, resource: FarPointer) {
    memory.free(resource, "MSReleaseResource");
}

/// The original's `MSOpenResFile`: opens the library of resources `name`, to be searched
/// after those opened before it, and gives its handle; nought where it cannot be loaded.
pub fn msopen_res_file(
    resources: &mut ResourceSystem,
    files: &mut impl LibraryFiles,
    name: &[u8],
) -> u16 {
    let Some(library) = files.load(name) else {
        stub_reporter();
        return 0;
    };
    let handle = resources
        .last_handle
        .checked_add(1)
        .expect("`MSOpenResFile` has given out every handle a library can have");
    resources.last_handle = handle;
    resources.libraries.push(OpenLibrary { handle, library });
    handle
}

/// The original's `stub_reporter`: an empty routine; the errors reported through it go
/// nowhere.
pub fn stub_reporter() {}

/// The original's `close_resource_dll`: closes the open library with `handle`, if there is
/// one; those opened after it move up in the search.
pub fn close_resource_dll(resources: &mut ResourceSystem, handle: u16) {
    if let Some(place) = resources
        .libraries
        .iter()
        .position(|open| open.handle == handle)
    {
        resources.libraries.remove(place);
    }
}
