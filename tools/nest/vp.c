// vp W H cmd...   m x y | l (click) | r (right click) | d | u | s n (scroll) | w ms | g x y ms (glide)
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <time.h>
#include <wayland-client.h>
#include "vp.h"
static struct zwlr_virtual_pointer_manager_v1*M;
static void g(void*d,struct wl_registry*r,uint32_t n,const char*i,uint32_t v){if(!strcmp(i,"zwlr_virtual_pointer_manager_v1"))M=wl_registry_bind(r,n,&zwlr_virtual_pointer_manager_v1_interface,1);}
static void gr(void*d,struct wl_registry*r,uint32_t n){}
static uint32_t t(){struct timespec s;clock_gettime(CLOCK_MONOTONIC,&s);return s.tv_sec*1000+s.tv_nsec/1000000;}
int main(int c,char**v){struct wl_display*D=wl_display_connect(0);struct wl_registry_listener L={g,gr};wl_registry_add_listener(wl_display_get_registry(D),&L,0);wl_display_roundtrip(D);if(!M)return 2;
struct zwlr_virtual_pointer_v1*p=zwlr_virtual_pointer_manager_v1_create_virtual_pointer(M,0);int W=atoi(v[1]),H=atoi(v[2]);double x=0,y=0;
#define B(b,s) zwlr_virtual_pointer_v1_button(p,t(),b,s);zwlr_virtual_pointer_v1_frame(p);wl_display_roundtrip(D);usleep(25000);
#define MV zwlr_virtual_pointer_v1_motion_absolute(p,t(),x,y,W,H);zwlr_virtual_pointer_v1_frame(p);wl_display_roundtrip(D);
for(int i=3;i<c;i++)switch(v[i][0]){case'm':x=atof(v[++i]);y=atof(v[++i]);MV usleep(25000);break;case'l':B(0x110,1)B(0x110,0)break;case'r':B(0x111,1)B(0x111,0)break;case'd':B(0x110,1)break;case'u':B(0x110,0)break;
case's':{int n=atoi(v[++i]);zwlr_virtual_pointer_v1_axis_source(p,0);zwlr_virtual_pointer_v1_axis_discrete(p,t(),0,wl_fixed_from_int(n*15),n);zwlr_virtual_pointer_v1_frame(p);wl_display_roundtrip(D);break;}
case'w':usleep(atoi(v[++i])*1000);break;case'g':{double X=atof(v[++i]),Y=atof(v[++i]);int n=atoi(v[++i])/8;double ox=x,oy=y;for(int k=1;k<=n;k++){double nx=ox+(X-ox)*k/n,ny=oy+(Y-oy)*k/n;zwlr_virtual_pointer_v1_motion(p,t(),wl_fixed_from_double(nx-x),wl_fixed_from_double(ny-y));zwlr_virtual_pointer_v1_frame(p);wl_display_roundtrip(D);x=nx;y=ny;usleep(8000);}break;}}
usleep(30000);wl_display_roundtrip(D);return 0;}
