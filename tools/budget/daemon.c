#include "mem.h"
#include <systemd/sd-bus.h>
#include <sys/socket.h>
#include <sys/un.h>
int main(void){ mem("daemon: start"); sd_bus*u=0,*s=0; sd_bus_open_user(&u); sd_bus_open_system(&s); int f=socket(AF_UNIX,SOCK_STREAM,0); (void)f; sd_bus_process(u,0); sd_bus_process(s,0); mem("daemon: + both D-Bus connections"); }
