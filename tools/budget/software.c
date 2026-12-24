#define _GNU_SOURCE
#include "mem.h"
#include <wayland-client.h>
#include <pango/pangocairo.h>
#include <sys/mman.h>
#include <unistd.h>
#include <systemd/sd-bus.h>
#include <lua.h>
#include <lauxlib.h>
#include <lualib.h>
static void draw(int w,int h,const char*t,const char*font){ int fd=memfd_create("b",0); ftruncate(fd,w*h*4); void*p=mmap(0,w*h*4,3,MAP_SHARED,fd,0);
 cairo_surface_t*s=cairo_image_surface_create_for_data(p,CAIRO_FORMAT_ARGB32,w,h,w*4); cairo_t*c=cairo_create(s); cairo_set_source_rgb(c,.1,.1,.12); cairo_paint(c); cairo_set_source_rgb(c,1,1,1);
 PangoLayout*l=pango_cairo_create_layout(c); PangoFontDescription*f=pango_font_description_from_string(font); pango_layout_set_font_description(l,f); pango_layout_set_text(l,t,-1); pango_cairo_show_layout(c,l); pango_font_description_free(f); g_object_unref(l); cairo_destroy(c); cairo_surface_destroy(s);}
int main(void){ mem("empty C program (+libs linked)"); struct wl_display*d=wl_display_connect(0); wl_display_roundtrip(d); 
 draw(1920,40,"Workspace 1 2 3  16:45  Wi-Fi 100%","sans 11"); draw(1920,40,"x","sans 11"); draw(480,900,"Launcher  Settings  Notifications","sans bold 14"); draw(480,900,"x","sans 11"); mem("+ wayland, bar+panel, Latin text");
 sd_bus*b=0; sd_bus_open_user(&b); lua_State*L=luaL_newstate(); luaL_openlibs(L); mem("+ D-Bus connection + Lua config");
 draw(480,900,"通知 設定 音量 黑齣 日本語 한국어","sans 14"); mem("+ Chinese/Japanese/Korean text"); return 0; }
