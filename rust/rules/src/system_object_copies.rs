//! Each code module's own copies of the routines that make and let go of the system's
//! objects the game holds: fonts and resource files.
//!
//! The original compiled these into every module that makes or lets go of such an object,
//! each from the same source, so each copy does what the first does.

use crate::drawing::Font;
use crate::host::{Resources, WindowSystem};
use crate::system_objects::{
    font_ctor_1008_d478, font_ctor_1008_d9c4, font_dtor_1008_d4b5, resource_file_ctor_1008_cf5a,
    resource_file_dtor_1008_cfa3, ResourceFile,
};

/// The original's `Font_ctor_1060_a8b0`: module 1060's copy of [`font_ctor_1008_d478`].
pub fn font_ctor_1060_a8b0(font: &mut Font) {
    font_ctor_1008_d478(font);
}

/// The original's `Font_ctor_1068_dd36`: module 1068's copy of [`font_ctor_1008_d478`].
pub fn font_ctor_1068_dd36(font: &mut Font) {
    font_ctor_1008_d478(font);
}

/// The original's `Font_ctor_1050_7f9b`: module 1050's copy of [`font_ctor_1008_d9c4`].
pub fn font_ctor_1050_7f9b(
    system: &mut impl WindowSystem,
    font: &mut Font,
    kind: i16,
    height: i16,
) {
    font_ctor_1008_d9c4(system, font, kind, height);
}

/// The original's `Font_dtor_1050_7ff9`: module 1050's copy of [`font_dtor_1008_d4b5`].
pub fn font_dtor_1050_7ff9(system: &mut impl WindowSystem, font: &Font) {
    font_dtor_1008_d4b5(system, font);
}

/// The original's `Font_dtor_1060_a8ed`: module 1060's copy of [`font_dtor_1008_d4b5`].
pub fn font_dtor_1060_a8ed(system: &mut impl WindowSystem, font: &Font) {
    font_dtor_1008_d4b5(system, font);
}

/// The original's `Font_dtor_1068_dd73`: module 1068's copy of [`font_dtor_1008_d4b5`].
pub fn font_dtor_1068_dd73(system: &mut impl WindowSystem, font: &Font) {
    font_dtor_1008_d4b5(system, font);
}

/// The original's `ResourceFile_ctor_1010_281e`: module 1010's copy of [`resource_file_ctor_1008_cf5a`].
pub fn resource_file_ctor_1010_281e(
    resources: &mut impl Resources,
    file: &mut ResourceFile,
    name: &[u8],
) {
    resource_file_ctor_1008_cf5a(resources, file, name);
}

/// The original's `ResourceFile_ctor_1060_8409`: module 1060's copy of [`resource_file_ctor_1008_cf5a`].
pub fn resource_file_ctor_1060_8409(
    resources: &mut impl Resources,
    file: &mut ResourceFile,
    name: &[u8],
) {
    resource_file_ctor_1008_cf5a(resources, file, name);
}

/// The original's `ResourceFile_dtor_1010_2867`: module 1010's copy of [`resource_file_dtor_1008_cfa3`].
pub fn resource_file_dtor_1010_2867(resources: &mut impl Resources, file: &ResourceFile) {
    resource_file_dtor_1008_cfa3(resources, file);
}

/// The original's `ResourceFile_dtor_1060_8452`: module 1060's copy of [`resource_file_dtor_1008_cfa3`].
pub fn resource_file_dtor_1060_8452(resources: &mut impl Resources, file: &ResourceFile) {
    resource_file_dtor_1008_cfa3(resources, file);
}
