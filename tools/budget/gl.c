#include "mem.h"
#include <wayland-client.h>
#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <GLES2/gl2.h>
int main(int a,char**v){ struct wl_display*d=wl_display_connect(0); EGLDisplay e=eglGetPlatformDisplay(EGL_PLATFORM_WAYLAND_KHR,d,0); eglInitialize(e,0,0); eglBindAPI(EGL_OPENGL_ES_API);
 EGLConfig c; EGLint n; eglChooseConfig(e,(EGLint[]){EGL_RENDERABLE_TYPE,EGL_OPENGL_ES2_BIT,EGL_NONE},&c,1,&n); EGLContext x=eglCreateContext(e,c,0,(EGLint[]){EGL_CONTEXT_CLIENT_VERSION,2,EGL_NONE}); if(!eglMakeCurrent(e,0,0,x)){puts("no context");return 1;}
 GLuint t,f; glGenTextures(1,&t); glBindTexture(GL_TEXTURE_2D,t); glTexImage2D(GL_TEXTURE_2D,0,GL_RGBA,1920,1080,0,GL_RGBA,GL_UNSIGNED_BYTE,0); glGenFramebuffers(1,&f); glBindFramebuffer(GL_FRAMEBUFFER,f); glFramebufferTexture2D(GL_FRAMEBUFFER,GL_COLOR_ATTACHMENT0,GL_TEXTURE_2D,t,0);
 const char*vs="attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}",*fs="precision mediump float;uniform vec2 r;void main(){vec2 q=abs(gl_FragCoord.xy-r)-r+12.;gl_FragColor=vec4(1.-smoothstep(0.,1.,length(max(q,0.))-12.));}";
 GLuint P=glCreateProgram(),s=glCreateShader(GL_VERTEX_SHADER); glShaderSource(s,1,&vs,0); glCompileShader(s); glAttachShader(P,s); s=glCreateShader(GL_FRAGMENT_SHADER); glShaderSource(s,1,&fs,0); glCompileShader(s); glAttachShader(P,s); glBindAttribLocation(P,0,"p"); glLinkProgram(P); glUseProgram(P);
 float q[]={-1,-1,1,-1,-1,1,1,1}; glEnableVertexAttribArray(0); glVertexAttribPointer(0,2,GL_FLOAT,0,0,q); glDrawArrays(GL_TRIANGLE_STRIP,0,4); unsigned char px[4]; glReadPixels(960,540,1,1,GL_RGBA,GL_UNSIGNED_BYTE,px); char nm[99]; snprintf(nm,99,"%s: %.16s",v[1],(char*)glGetString(GL_RENDERER)); mem(nm); return glGetError(); }
