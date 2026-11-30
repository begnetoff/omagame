#include <wayland-client.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include <stdint.h>
#include "pointer-protocol.h"
static struct zwlr_virtual_pointer_manager_v1 *manager;
static void global(void *data,struct wl_registry *registry,uint32_t id,const char *interface,uint32_t version) {
    (void)data;(void)version;
    if(strcmp(interface,"zwlr_virtual_pointer_manager_v1")==0)
        manager=wl_registry_bind(registry,id,&zwlr_virtual_pointer_manager_v1_interface,1);
}
static void removed(void *data,struct wl_registry *registry,uint32_t id){(void)data;(void)registry;(void)id;}
int main(void) {
    const char *runtime=getenv("XDG_RUNTIME_DIR");
    if(!runtime || strncmp(runtime,"/tmp/abs-dpi-",13))return 2;
    struct wl_display *display=wl_display_connect(NULL);
    if(!display)return 3;
    struct wl_registry *registry=wl_display_get_registry(display);
    struct wl_registry_listener listener={global,removed};
    wl_registry_add_listener(registry,&listener,NULL);wl_display_roundtrip(display);
    if(!manager)return 4;
    struct zwlr_virtual_pointer_v1 *pointer=zwlr_virtual_pointer_manager_v1_create_virtual_pointer(manager,NULL);
    zwlr_virtual_pointer_v1_button(pointer,0,272,1);zwlr_virtual_pointer_v1_frame(pointer);wl_display_roundtrip(display);
    usleep(180000);
    zwlr_virtual_pointer_v1_button(pointer,180,272,0);zwlr_virtual_pointer_v1_frame(pointer);wl_display_roundtrip(display);
    zwlr_virtual_pointer_v1_destroy(pointer);zwlr_virtual_pointer_manager_v1_destroy(manager);
    wl_display_roundtrip(display);wl_display_disconnect(display);return 0;
}
