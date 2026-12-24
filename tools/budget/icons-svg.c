#include "mem.h"
#include <librsvg/rsvg.h>
int main(int a,char**v){ mem("icons: librsvg linked"); int n=0; for(int i=1;i<a;i++){RsvgHandle*h=rsvg_handle_new_from_file(v[i],0); if(!h)continue; cairo_surface_t*o=cairo_image_surface_create(CAIRO_FORMAT_ARGB32,32,32);cairo_t*c=cairo_create(o);RsvgRectangle r={0,0,32,32};rsvg_handle_render_document(h,c,&r,0);cairo_destroy(c);g_object_unref(h);n++;} char b[60];snprintf(b,60,"icons: %d SVG kept at 32 px",n);mem(b);}
