#include "mem.h"
#include <pango/pangocairo.h>
#include <time.h>
static double now(void){struct timespec t;clock_gettime(CLOCK_PROCESS_CPUTIME_ID,&t);return t.tv_sec*1e3+t.tv_nsec/1e6;}
static void rr(cairo_t*c,double x,double y,double w,double h,double r){cairo_new_sub_path(c);cairo_arc(c,x+w-r,y+r,r,-1.5708,0);cairo_arc(c,x+w-r,y+h-r,r,0,1.5708);cairo_arc(c,x+r,y+h-r,r,1.5708,3.1416);cairo_arc(c,x+r,y+r,r,3.1416,4.7124);cairo_close_path(c);}
static int cmp(const void*a,const void*b){double d=*(double*)a-*(double*)b;return(d>0)-(d<0);}
static void run(const char*n,int w,int h,int rows,int clip){ cairo_surface_t*s=cairo_image_surface_create(CAIRO_FORMAT_ARGB32,w,h); cairo_t*c=cairo_create(s); PangoLayout*l=pango_cairo_create_layout(c); PangoFontDescription*f=pango_font_description_from_string("sans 12"); pango_layout_set_font_description(l,f); static double t[400];
 for(int i=0;i<400;i++){ double a=now(); cairo_save(c); if(clip){cairo_rectangle(c,0,(i%rows)*h/rows,w,2*h/rows);cairo_clip(c);} cairo_set_operator(c,CAIRO_OPERATOR_SOURCE); cairo_set_source_rgba(c,0,0,0,0); cairo_paint(c); cairo_set_operator(c,CAIRO_OPERATOR_OVER); rr(c,0,0,w,h,16); cairo_set_source_rgb(c,.1,.1,.12); cairo_fill(c);
  for(int r=0;r<rows;r++){ double y=r*(double)h/rows; if(clip&&(r<i%rows-1||r>i%rows+2))continue; rr(c,8,y+3,w-16,(double)h/rows-6,10); cairo_set_source_rgb(c,r==i%rows?.3:.15,.16,.2); cairo_fill(c); char b[80]; snprintf(b,80,"Item %d  設定 volume %d%%",r,i%100); pango_layout_set_text(l,b,-1); cairo_set_source_rgb(c,1,1,1); cairo_move_to(c,24,y+12); pango_cairo_show_layout(c,l);} cairo_restore(c); cairo_surface_flush(s); t[i]=now()-a; }
 qsort(t,400,sizeof*t,cmp); printf("%-44s typical %5.2f ms  worst 1%% %5.2f ms  (144 Hz allows 6.9)\n",n,t[200],t[396]); }
int main(void){ run("bar 1920x40, full redraw",1920,40,1,0); run("panel 480x900, 14 rows, full redraw",480,900,14,0); run("panel 480x900, only changed rows",480,900,14,1); run("big panel 1100x700, 14 rows, full redraw",1100,700,14,0); mem("after all of it"); }
