#include "mem.h"
#include <cairo.h>
int main(int a,char**v){ mem("icons: start (cairo only)"); int n=0; for(int i=1;i<a;i++){cairo_surface_t*s=cairo_image_surface_create_from_png(v[i]); if(!cairo_surface_status(s)){cairo_surface_t*o=cairo_image_surface_create(CAIRO_FORMAT_ARGB32,32,32);cairo_t*c=cairo_create(o);double k=32./cairo_image_surface_get_width(s);cairo_scale(c,k,k);cairo_set_source_surface(c,s,0,0);cairo_paint(c);cairo_destroy(c);n++;} cairo_surface_destroy(s);} char b[60];snprintf(b,60,"icons: %d PNG kept at 32 px",n);mem(b);}
