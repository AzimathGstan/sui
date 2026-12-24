#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <dirent.h>
static void mem(const char*n){ char l[512]; long rss=0,pss=0,an=0,v; FILE*f=fopen("/proc/self/smaps_rollup","r");
 while(fgets(l,sizeof l,f)){ if(sscanf(l,"Rss: %ld",&v)==1)rss=v; if(sscanf(l,"Pss: %ld",&v)==1)pss=v; if(sscanf(l,"Anonymous: %ld",&v)==1)an=v; } fclose(f);
 long g=0; char seen[4096]=""; DIR*d=opendir("/proc/self/fdinfo"); struct dirent*e; while((e=readdir(d))){ char p[300]; snprintf(p,300,"/proc/self/fdinfo/%s",e->d_name); if(!(f=fopen(p,"r")))continue; char id[64]=""; long m=0; while(fgets(l,sizeof l,f)){ if(!strncmp(l,"drm-client-id:",14)){snprintf(id,64,"[%.40s]",l+14);} if(sscanf(l,"drm-total-vram: %ld",&v)==1||sscanf(l,"drm-total-gtt: %ld",&v)==1)m+=v; } fclose(f); if(*id&&!strstr(seen,id)){strcat(seen,id);g+=m;} } closedir(d);
 printf("%-34s strict(RSS) %6.1f MB   shared-out(PSS) %6.1f   private %6.1f   GPU %5.1f\n",n,rss/1024.,pss/1024.,an/1024.,g/1024.); fflush(stdout); }
