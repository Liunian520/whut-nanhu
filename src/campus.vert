#version 100
precision highp float;
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
uniform mat4 Model;
uniform mat4 Projection;
uniform vec4 View;
varying vec3 P;
varying vec4 C;
varying vec3 ST;
varying vec3 N;
varying vec2 lightUv;
varying vec3 clip;
void main(){
 P=position;
 if(normal.w==4. && View.w>=0.){
    float waves=sin(dot(P.xz,vec2(.68,.8))+View.w*1.5)
               +.55*sin(dot(P.xz,vec2(-.46,1.22))-View.w*1.86);
    P.y+=.013*waves*smoothstep(.25,.75,color0.r/255.);
 }
 N=normal.xyz;
 C=color0/255.;
 ST=vec3(texcoord,normal.w);
 lightUv=(P.xz+P.y*vec2(1.08,-0.64))/1600.+0.5;
 if(View.w<0.) gl_Position=vec4(lightUv*2.-1.,0.99-P.y*0.018,1.);
 else {
    gl_Position=Projection*Model*vec4(P,1.);
    clip=gl_Position.xyw;
    if(normal.w==9.) gl_Position.z=gl_Position.w*.9999999;
 }
}
