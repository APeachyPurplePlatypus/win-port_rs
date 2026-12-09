//! The game's own ways to the resources the system keeps for it. Each part of the program
//! has its own copies of these routines.

use crate::far_pointer::FarPointer;
use crate::host::Resources;

/// The four letters that say what kind a resource is of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceKind(pub [u8; 4]);

/// A loaded resource, as the system knows it; nought for none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceRef(pub u32);

impl ResourceRef {
    pub const NONE: ResourceRef = ResourceRef(0);
}

/// The original's `MSGetResource_1010_2d16`: the resource of a kind with a number, loaded, or
/// none.
pub fn msget_resource_1010_2d16(
    resources: &mut impl Resources,
    kind: &ResourceKind,
    number: i16,
) -> ResourceRef {
    resources.resource(kind, number)
}

/// The original's `MSGetResource_1060_8884`: the resource of a kind with a number, loaded, or
/// none.
pub fn msget_resource_1060_8884(
    resources: &mut impl Resources,
    kind: &ResourceKind,
    number: i16,
) -> ResourceRef {
    resources.resource(kind, number)
}

/// The original's `resource_find_1040_a976`: the resource of a kind with a name, loaded, or
/// none.
pub fn resource_find_1040_a976(
    resources: &mut impl Resources,
    kind: &ResourceKind,
    name: &mut [u8],
) -> ResourceRef {
    resources.named_resource(kind, name)
}

/// The original's `resource_find_1050_8d9c`: the resource of a kind with a name, loaded, or
/// none.
pub fn resource_find_1050_8d9c(
    resources: &mut impl Resources,
    kind: &ResourceKind,
    name: &mut [u8],
) -> ResourceRef {
    resources.named_resource(kind, name)
}

/// The original's `MSLockResource_1010_2d39`: holds a loaded resource in place and says where
/// its bytes are.
pub fn mslock_resource_1010_2d39(
    resources: &mut impl Resources,
    resource: ResourceRef,
) -> FarPointer {
    resources.lock_resource(resource)
}

/// The original's `MSLockResource_1040_a99c`: holds a loaded resource in place and says where
/// its bytes are.
pub fn mslock_resource_1040_a99c(
    resources: &mut impl Resources,
    resource: ResourceRef,
) -> FarPointer {
    resources.lock_resource(resource)
}

/// The original's `MSLockResource_1050_8dc2`: holds a loaded resource in place and says where
/// its bytes are.
pub fn mslock_resource_1050_8dc2(
    resources: &mut impl Resources,
    resource: ResourceRef,
) -> FarPointer {
    resources.lock_resource(resource)
}

/// The original's `MSLockResource_1060_88a7`: holds a loaded resource in place and says where
/// its bytes are.
pub fn mslock_resource_1060_88a7(
    resources: &mut impl Resources,
    resource: ResourceRef,
) -> FarPointer {
    resources.lock_resource(resource)
}

/// The original's `MSUnlockResource_1010_2d72`: lets go of a resource held in place.
pub fn msunlock_resource_1010_2d72(resources: &mut impl Resources, resource: ResourceRef) {
    resources.unlock_resource(resource);
}

/// The original's `MSUnlockResource_1040_a9bc`: lets go of a resource held in place.
pub fn msunlock_resource_1040_a9bc(resources: &mut impl Resources, resource: ResourceRef) {
    resources.unlock_resource(resource);
}

/// The original's `MSUnlockResource_1050_8e02`: lets go of a resource held in place.
pub fn msunlock_resource_1050_8e02(resources: &mut impl Resources, resource: ResourceRef) {
    resources.unlock_resource(resource);
}

/// The original's `MSReleaseResource_1010_2d8e`: gives a loaded resource back to the system.
pub fn msrelease_resource_1010_2d8e(resources: &mut impl Resources, resource: ResourceRef) {
    resources.release_resource(resource);
}

/// The original's `MSReleaseResource_1040_a9d8`: gives a loaded resource back to the system.
pub fn msrelease_resource_1040_a9d8(resources: &mut impl Resources, resource: ResourceRef) {
    resources.release_resource(resource);
}

/// The original's `MSReleaseResource_1050_8e1e`: gives a loaded resource back to the system.
pub fn msrelease_resource_1050_8e1e(resources: &mut impl Resources, resource: ResourceRef) {
    resources.release_resource(resource);
}
