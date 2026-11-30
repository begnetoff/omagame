// viewporter.xml

use super::super::libwayland_client::{wl_interface, wl_message};
use crate::wayland_interface;

wayland_interface!(
    wp_viewporter_interface,
    wp_viewporter,
    1,
    [
        (destroy, "", ()),
        (get_viewport, "no", (wp_viewport_interface))
    ],
    []
);

wayland_interface!(
    wp_viewport_interface,
    wp_viewport,
    1,
    [
        (destroy, "", ()),
        (set_source, "ffff", ()),
        (set_destination, "ii", ())
    ],
    []
);

static mut VIEWPORT_TYPES: [*const wl_interface; 2] = [std::ptr::null(); 2];
pub unsafe fn init(surface: *const wl_interface) {
    VIEWPORT_TYPES = [&wp_viewport_interface, surface];
    let methods = wp_viewporter_interface.methods as *mut wl_message;
    (*methods.add(1)).types = std::ptr::addr_of!(VIEWPORT_TYPES) as _;
}
