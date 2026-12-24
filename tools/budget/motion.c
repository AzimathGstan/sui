#define _GNU_SOURCE
#include "mem.h"
#include "xdg-shell.h"
#include "viewporter.h"
#include "layer.h"
#include <wayland-client.h>
#include <cairo.h>
#include <sys/mman.h>
#include <unistd.h>
#include <time.h>
#include <math.h>
enum{W=1920,H=1080,BW=2054,BH=1156};
static struct wl_compositor*co;static struct wl_shm*sh;static struct xdg_wm_base*wb;static struct wp_viewporter*vp;static struct wp_viewport*v;static struct wl_surface*s;static int ready,frames,redraw;static cairo_surface_t*img;static struct{struct wl_buffer*b;void*p;}bf[2];
static double clk(clockid_t c){struct timespec t;clock_gettime(c,&t);return t.tv_sec+t.tv_nsec/1e9;}
static struct zwlr_layer_shell_v1*ls;static struct wl_subcompositor*sc;static struct wl_subsurface*ss;static struct wl_surface*cs;static char M;
static void g(void*d,struct wl_registry*r,uint32_t n,const char*i,uint32_t ver){if(!strcmp(i,"wl_compositor"))co=wl_registry_bind(r,n,&wl_compositor_interface,4);if(!strcmp(i,"zwlr_layer_shell_v1"))ls=wl_registry_bind(r,n,&zwlr_layer_shell_v1_interface,1);if(!strcmp(i,"wl_subcompositor"))sc=wl_registry_bind(r,n,&wl_subcompositor_interface,1);if(!strcmp(i,"wl_shm"))sh=wl_registry_bind(r,n,&wl_shm_interface,1);if(!strcmp(i,"xdg_wm_base"))wb=wl_registry_bind(r,n,&xdg_wm_base_interface,1);if(!strcmp(i,"wp_viewporter"))vp=wl_registry_bind(r,n,&wp_viewporter_interface,1);}
static void gx(void*d,struct wl_registry*r,uint32_t n){} static const struct wl_registry_listener rl={g,gx};
static void ping(void*d,struct xdg_wm_base*b,uint32_t n){xdg_wm_base_pong(b,n);} static const struct xdg_wm_base_listener wl={ping};
static void conf(void*d,struct xdg_surface*x,uint32_t n){xdg_surface_ack_configure(x,n);ready=1;} static const struct xdg_surface_listener xl={conf};
static void tc(void*d,struct xdg_toplevel*t,int32_t w,int32_t h,struct wl_array*a){} static void cl(void*d,struct xdg_toplevel*t){} static const struct xdg_toplevel_listener tl={tc,cl};
static struct wl_buffer*mk(int w,int h,void**p){int f=memfd_create("b",0);ftruncate(f,w*h*4);*p=mmap(0,w*h*4,3,MAP_SHARED,f,0);struct wl_shm_pool*q=wl_shm_create_pool(sh,f,w*h*4);struct wl_buffer*b=wl_shm_pool_create_buffer(q,0,w,h,w*4,WL_SHM_FORMAT_XRGB8888);close(f);return b;}
static void paint(cairo_t*c){cairo_pattern_t*p=cairo_pattern_create_linear(0,0,BW,BH);cairo_pattern_add_color_stop_rgb(p,0,.1,.1,.3);cairo_pattern_add_color_stop_rgb(p,1,.7,.3,.4);cairo_set_source(c,p);cairo_paint(c);cairo_set_source_rgb(c,1,1,1);cairo_set_font_size(c,60);for(int i=0;i<20;i++){char b[9];snprintf(b,9,"%d",i);cairo_move_to(c,i*103,500);cairo_show_text(c,b);cairo_rectangle(c,i*103,520,4,200);cairo_fill(c);}cairo_pattern_destroy(p);}
static void step(void); static void fd_(void*d,struct wl_callback*c,uint32_t t){wl_callback_destroy(c);frames++;step();} static const struct wl_callback_listener fl={fd_};
static void lc(void*d,struct zwlr_layer_surface_v1*l,uint32_t n,uint32_t w,uint32_t hh){zwlr_layer_surface_v1_ack_configure(l,n);ready=1;} static void lx(void*d,struct zwlr_layer_surface_v1*l){exit(0);} static const struct zwlr_layer_surface_v1_listener ll={lc,lx};
static void step(void){double x=67+66*sin(clk(CLOCK_MONOTONIC)*2);wl_callback_add_listener(wl_surface_frame(s),&fl,0);
 if(M=='v'||M=='d'){wp_viewport_set_source(v,wl_fixed_from_double(x),wl_fixed_from_int(38),wl_fixed_from_int(W),wl_fixed_from_int(H));if(M=='d')wl_surface_damage_buffer(s,0,0,BW,BH);}
 else if(M=='s'){wl_subsurface_set_position(ss,-(int)lround(x),-38);}
 else if(M=='r'){int k=frames&1;cairo_surface_t*o=cairo_image_surface_create_for_data(bf[k].p,CAIRO_FORMAT_RGB24,W,H,W*4);cairo_t*c=cairo_create(o);cairo_set_source_surface(c,img,-x,-38);cairo_paint(c);cairo_destroy(c);cairo_surface_destroy(o);wl_surface_attach(s,bf[k].b,0,0);wl_surface_damage_buffer(s,0,0,W,H);}
 wl_surface_commit(s);}
int main(int a,char**av){M=av[1][0];double secs=atof(av[2]);struct wl_display*d=wl_display_connect(0);struct wl_registry*r=wl_display_get_registry(d);wl_registry_add_listener(r,&rl,0);wl_display_roundtrip(d);
 s=wl_compositor_create_surface(co);struct zwlr_layer_surface_v1*l=zwlr_layer_shell_v1_get_layer_surface(ls,s,0,0,"suitest");zwlr_layer_surface_v1_add_listener(l,&ll,0);zwlr_layer_surface_v1_set_anchor(l,15);zwlr_layer_surface_v1_set_exclusive_zone(l,-1);wl_surface_commit(s);while(!ready)wl_display_dispatch(d);
 void*p;if(M=='r'){img=cairo_image_surface_create(CAIRO_FORMAT_RGB24,BW,BH);cairo_t*c=cairo_create(img);paint(c);cairo_destroy(c);for(int i=0;i<2;i++)bf[i].b=mk(W,H,&bf[i].p);}
 else{struct wl_buffer*b=mk(BW,BH,&p);cairo_surface_t*o=cairo_image_surface_create_for_data(p,CAIRO_FORMAT_RGB24,BW,BH,BW*4);cairo_t*c=cairo_create(o);paint(c);cairo_destroy(c);cairo_surface_destroy(o);
  if(M=='s'){struct wl_buffer*bb=mk(W,H,&p);wl_surface_attach(s,bb,0,0);wl_surface_damage_buffer(s,0,0,W,H);cs=wl_compositor_create_surface(co);ss=wl_subcompositor_get_subsurface(sc,cs,s);wl_surface_attach(cs,b,0,0);wl_surface_damage_buffer(cs,0,0,BW,BH);wl_surface_commit(cs);}
  else{v=wp_viewporter_get_viewport(vp,s);wp_viewport_set_destination(v,W,H);wp_viewport_set_source(v,wl_fixed_from_int(67),wl_fixed_from_int(38),wl_fixed_from_int(W),wl_fixed_from_int(H));wl_surface_attach(s,b,0,0);wl_surface_damage_buffer(s,0,0,BW,BH);}}
 if(M=='n'){wl_surface_commit(s);}else step(); double t0=clk(CLOCK_MONOTONIC),c0=clk(CLOCK_PROCESS_CPUTIME_ID);while(clk(CLOCK_MONOTONIC)-t0<secs){if(M=='n'){wl_display_roundtrip(d);usleep(200000);}else if(wl_display_dispatch(d)<0)break;}double T=clk(CLOCK_MONOTONIC)-t0;
 printf("%-10s own CPU %5.2f%% callbacks/s %.0f\n",av[1],100*(clk(CLOCK_PROCESS_CPUTIME_ID)-c0)/T,frames/T);}
