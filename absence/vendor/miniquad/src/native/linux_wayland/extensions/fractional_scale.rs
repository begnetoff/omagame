// wp_fractional_scale_v1, version 1, wayland-protocols (MIT).
// Protocol copyright and complete specification: fractional-scale-v1.xml.
use super::super::libwayland_client::{wl_interface, wl_message};
use crate::wayland_interface;
wayland_interface!(
    wp_fractional_scale_manager_v1_interface,
    wp_fractional_scale_manager_v1,
    1,
    [
        (destroy, "", ()),
        (
            get_fractional_scale,
            "no",
            (wp_fractional_scale_v1_interface)
        )
    ],
    []
);
wayland_interface!(
    wp_fractional_scale_v1_interface,
    wp_fractional_scale_v1,
    1,
    [(destroy, "", ())],
    [("preferred_scale", "u")]
);
#[repr(C)]
pub struct ScaleListener {
    pub preferred_scale:
        unsafe extern "C" fn(*mut core::ffi::c_void, *mut wp_fractional_scale_v1, u32),
}

// Fill both generated argument-type entries, including the dynamically loaded
// core wl_surface interface. libwayland can inspect the object argument too.
static mut MANAGER_TYPES: [*const wl_interface; 2] = [std::ptr::null(); 2];
pub unsafe fn init(surface: *const wl_interface) {
    MANAGER_TYPES = [&wp_fractional_scale_v1_interface, surface];
    let methods = wp_fractional_scale_manager_v1_interface.methods as *mut wl_message;
    (*methods.add(1)).types = std::ptr::addr_of!(MANAGER_TYPES) as _;
}
