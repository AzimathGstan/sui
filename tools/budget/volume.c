#include "mem.h"
#include <pipewire/pipewire.h>
int main(void){ pw_init(0,0); struct pw_main_loop*l=pw_main_loop_new(0); struct pw_context*c=pw_context_new(pw_main_loop_get_loop(l),0,0); struct pw_core*k=pw_context_connect(c,0,0); (void)k; for(int i=0;i<20;i++)pw_loop_iterate(pw_main_loop_get_loop(l),20); mem("volume via PipeWire library"); }
