#define _GNU_SOURCE
#include "mem.h"
#include <wayland-client.h>
#include <pango/pangocairo.h>
#include <pipewire/pipewire.h>
#include <systemd/sd-bus.h>
#include <sys/mman.h>
#include <unistd.h>
#include <fcntl.h>
static PangoContext*pc;
static cairo_surface_t*buf(int w,int h){int f=memfd_create("b",0);ftruncate(f,w*h*4);void*p=mmap(0,w*h*4,3,MAP_SHARED,f,0);close(f);cairo_surface_t*s=cairo_image_surface_create_for_data(p,CAIRO_FORMAT_ARGB32,w,h,w*4);cairo_t*c=cairo_create(s);cairo_set_source_rgb(c,.1,.1,.12);cairo_paint(c);cairo_destroy(c);return s;}
static void txt(cairo_surface_t*s,double x,double y,const char*font,const char*t){cairo_t*c=cairo_create(s);PangoLayout*l=pango_cairo_create_layout(c);PangoFontDescription*f=pango_font_description_from_string(font);pango_layout_set_font_description(l,f);pango_layout_set_text(l,t,-1);cairo_set_source_rgb(c,1,1,1);cairo_move_to(c,x,y);pango_cairo_show_layout(c,l);pango_font_description_free(f);g_object_unref(l);cairo_destroy(c);}
int main(int a,char**v){ int part=atoi(v[1]); const char*cjk=v[2]; char f[200],n[90];
 struct wl_display*d=wl_display_connect(0);wl_display_roundtrip(d);sd_bus*b=0;sd_bus_open_user(&b);
 cairo_surface_t*bar=buf(1920,32),*bar2=buf(1920,32);txt(bar,10,6,"Noto Sans 11","1 2 3 4 5   Firefox   16:45   Wi-Fi  80%");txt(bar2,10,6,"Noto Sans Bold 11","1 2 3 4 5");
 if(part==0){mem("UI: bar only, Latin text");return 0;}
 int ic=open("build/icons.bin",O_RDONLY);unsigned char*im=mmap(0,566*4096,PROT_READ,MAP_SHARED,ic,0);
 cairo_surface_t*l=buf(640,480),*q=buf(400,560),*p1=buf(400,120),*p2=buf(400,120),*osd=buf(260,60);
 for(int i=0;i<9;i++){cairo_surface_t*s=cairo_image_surface_create_for_data(im+i*4096,CAIRO_FORMAT_ARGB32,32,32,128);cairo_t*c=cairo_create(l);cairo_set_source_surface(c,s,16,20+i*48);cairo_paint(c);cairo_destroy(c);txt(l,60,26+i*48,"Noto Sans 12","Application name");}
 txt(q,20,20,"Noto Sans 12","Network Bluetooth Audio Brightness");txt(p1,20,20,"Noto Sans Bold 12","New message");txt(p2,20,20,"Noto Sans 11","Download finished");txt(osd,20,20,"Noto Sans 12","Volume 40%");
 if(part==1){mem("UI: every panel open, Latin text");return 0;}
 snprintf(f,200,"%s 12",cjk);txt(p1,20,60,f,"新消息：明天下午三點開會，請準時參加。通知設定音量");snprintf(n,90,"UI: all + Chinese, %.22s",cjk);mem(n);return 0;}
