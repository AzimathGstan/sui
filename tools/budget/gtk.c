#include "mem.h"
#include <gtk/gtk.h>
int main(int a,char**v){ gtk_init(); GtkWidget*w=gtk_window_new(),*b=gtk_box_new(0,8); gtk_box_append(GTK_BOX(b),gtk_label_new("Workspace 1 2 3  16:45")); gtk_box_append(GTK_BOX(b),gtk_button_new_with_label("Settings")); gtk_window_set_child(GTK_WINDOW(w),b); gtk_window_set_default_size(GTK_WINDOW(w),1920,40); gtk_widget_realize(w); while(g_main_context_iteration(0,0)); char n[99]; snprintf(n,99,"GTK4 window, %s",v[1]); mem(n); return 0; }
