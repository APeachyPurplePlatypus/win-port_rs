//! Getting a drawing port ready before it is given a size.

use crate::drawing::Port;
use crate::host::Drawing;

fn leave_port_without_surface(host: &mut impl Drawing, port: &mut Port) {
    host.init_port_sized(port, 0, 0);
}

/// The original's `GRPort_Init_wh_1008_d6e7`: makes a drawing port anew with no width and no height,
/// which leaves it without a surface.
pub fn grport_init_wh_1008_d6e7(host: &mut impl Drawing, port: &mut Port) {
    leave_port_without_surface(host, port);
}

/// The original's `GRPort_Init_wh_1010_ee8c`: makes a drawing port anew with no width and no height,
/// which leaves it without a surface.
pub fn grport_init_wh_1010_ee8c(host: &mut impl Drawing, port: &mut Port) {
    leave_port_without_surface(host, port);
}

/// The original's `GRPort_Init_wh_1020_af30`: makes a drawing port anew with no width and no height,
/// which leaves it without a surface.
pub fn grport_init_wh_1020_af30(host: &mut impl Drawing, port: &mut Port) {
    leave_port_without_surface(host, port);
}

/// The original's `GRPort_Init_wh_1040_b0c8`: makes a drawing port anew with no width and no height,
/// which leaves it without a surface.
pub fn grport_init_wh_1040_b0c8(host: &mut impl Drawing, port: &mut Port) {
    leave_port_without_surface(host, port);
}

/// The original's `GRPort_Init_wh_1048_e613`: makes a drawing port anew with no width and no height,
/// which leaves it without a surface.
pub fn grport_init_wh_1048_e613(host: &mut impl Drawing, port: &mut Port) {
    leave_port_without_surface(host, port);
}

/// The original's `GRPort_Init_wh_1050_91ea`: makes a drawing port anew with no width and no height,
/// which leaves it without a surface.
pub fn grport_init_wh_1050_91ea(host: &mut impl Drawing, port: &mut Port) {
    leave_port_without_surface(host, port);
}

/// The original's `GRPort_Init_wh_1058_c064`: makes a drawing port anew with no width and no height,
/// which leaves it without a surface.
pub fn grport_init_wh_1058_c064(host: &mut impl Drawing, port: &mut Port) {
    leave_port_without_surface(host, port);
}

/// The original's `GRPort_Init_wh_1060_65fc`: makes a drawing port anew with no width and no height,
/// which leaves it without a surface.
pub fn grport_init_wh_1060_65fc(host: &mut impl Drawing, port: &mut Port) {
    leave_port_without_surface(host, port);
}

/// The original's `GRPort_Init_wh_1060_88c7`: makes a drawing port anew with no width and no height,
/// which leaves it without a surface.
pub fn grport_init_wh_1060_88c7(host: &mut impl Drawing, port: &mut Port) {
    leave_port_without_surface(host, port);
}
