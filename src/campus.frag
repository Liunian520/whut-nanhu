#version 100
precision highp float;
varying vec3 P;
varying vec4 C;
varying vec3 ST;
varying vec3 N;
varying vec2 lightUv;
varying vec3 clip;
uniform sampler2D Grain;
uniform sampler2D Dynamic;
uniform sampler2D Shadow;
uniform sampler2D Leaves;
uniform sampler2D Reflection;
uniform vec4 WakeA;
uniform vec4 WakeB;
uniform vec4 WakeC;
uniform vec4 Flow;
uniform vec4 Entry;
uniform vec4 View;
uniform vec4 Player;
float noise(vec2 p){return texture2D(Grain,fract(p/512.)).r;}
float wake(vec4 bird,vec2 p){
 vec2 delta=p-bird.xy;
 float back=-dot(delta,bird.zw);
 float side=abs(dot(delta,vec2(bird.w,-bird.z)));
 float v=side-.105-.39*back;
 float trail=smoothstep(-.09,.19,back)*(1.-smoothstep(.45,1.58,back));
 float wave=sin(v*91.)*exp(-13.*abs(v))*trail;
 float r=length(delta*1.3);
 return wave+sin(r*44.-View.w*5.)*.41*exp(-2.1*r);
}
float tile(vec2 st,float edge){
 vec2 w=abs(fract(st)-.5);
 return smoothstep(.5-edge,.5,max(w.x,w.y));
}
float visibility(vec2 offset){
 vec2 h=texture2D(Shadow,lightUv+offset/2048.).rg;
 return smoothstep(-.16,.09,P.y-dot(h,vec2(100.,100./255.))+.09);
}
vec3 sky(vec3 ray){
 vec3 sun=normalize(vec3(-1.08,1.,.64));
 float a=max(0.,dot(ray,sun));
 vec3 hue=mix(vec3(.895,.879,.857),vec3(.232,.451,.659),smoothstep(-.08,.54,ray.y));
 vec2 u=ray.xz*35./max(.035,ray.y+.06)+vec2(View.w*.45,0.);
 float f=texture2D(Grain,fract(u/512.)).g*.68+texture2D(Grain,fract(u/169.)).g*.32;
 float cloud=smoothstep(.47,.69,f)*smoothstep(.02,.16,ray.y);
 return mix(hue,vec3(.99,.971,.953),.83*cloud)+vec3(1.,.83,.5)*(.31*pow(a,12.)+.64*pow(a,170.)+pow(a,1800.));
}
void main(){
 float t=ST.z;
 vec3 base=C.rgb;
 if(t>5.5 && t<6.5){
  vec4 leaf=texture2D(Leaves,ST.xy);
  if(t>6.15){
   if(leaf.g<.43)discard;
   base=mix(base*vec3(.68,.36,.38),base*1.14,leaf.b);
  }else{
   if(leaf.a<.46)discard;
   base*=.43+leaf.r*.86;
  }
 }
 if(View.w<0.){
  if(P.y<.14 || (t>26.5 && t<27.5))discard;
  float h=P.y*.01;
  gl_FragColor=vec4(floor(h*255.)/255.,fract(h*255.),0.,1.);
  return;
 }
 vec3 eye=P-View.xyz;
 float dist=length(eye);
 vec3 ray=eye/max(.001,dist);
 if(t>14.5 && t<15.5){gl_FragColor=vec4(1.,.967,.84,1.);return;}
 if(t>8.5 && t<9.5){gl_FragColor=vec4(sky(ray),1.);return;}
 vec2 p=P.xz;
 float fade=1.-smoothstep(13.,78.,dist);
 vec2 uv=abs(N.y)>.55?p:vec2(abs(N.x)>.5?P.z:P.x,P.y);
 vec3 pattern=texture2D(Grain,fract(uv*.115)).rgb-.5;
 float grain=pattern.r*fade;
 float broad=pattern.g*mix(1.,.26,smoothstep(75.,280.,dist));
 float shade=visibility(vec2(-.4,-.3))+visibility(vec2(.33,-.45))+visibility(vec2(-.32,.4))+visibility(vec2(.45,.31));
 shade*=.25;
 if(P.y>.15 && t!=6. && t!=10. && abs(N.y)<.55){
    // Back off self-shadowing on vertical faces at oblique angles.
    shade=mix(shade,.68,.54);
 }
 if(t>28.5){
    vec2 rock=vec2(P.x*.44-P.z*.9,P.y);
    float strata=noise(rock*vec2(36.,83.))-.5;
    float quartz=noise(rock*504.)-.5;
    float grit=noise(rock*142.)-.5;
    base*=1.+.42*strata+.35*grit+.44*quartz+.16*grain;
    base*=.76+.24*smoothstep(.35,1.53,P.y);
 }else if(t>27.5){
    // Standing seams run from the lantern to the eaves, one group per sheet.
    float seam=1.-smoothstep(.006,.026,min(ST.x,1.-ST.x));
    float detail=1.-smoothstep(65.,245.,dist);
    base*=1.+.17*broad+.12*grain+.019*cos(6.283*ST.x)+detail*(.037*cos(18.85*ST.x)-.14*seam);
    base+=vec3(.075,.056,.029)*max(.0,-N.x);
 }else if(t>26.5){
    vec2 net=ST.xy*vec2(abs(N.x)>.6?10.:39.,abs(N.y)>.6?4.:13.);
    if(tile(net,.065)<.32)discard;
 }else if(t>25.5){
    // Radial mullions and sky reflections on the projecting gym glazing.
    vec3 refl=reflect(ray,normalize(N));
    float skyBand=smoothstep(-.16,.52,refl.y+.05*broad);
    base=mix(base*vec3(.46,.77,.73),vec3(.27,.62,.76),skyBand*.74);
    base+=.09*broad+.035*cos(6.283*ST.x);
    base=mix(base,vec3(.06,.15,.18),.74*(1.-smoothstep(.005,.026,min(ST.x,1.-ST.x))));
 }else if(t>.5 && t<1.5){
    vec2 grid=p*vec2(1.,1.6);
    grid.x+=mod(floor(grid.y),2.)*.5;
    float stone=mix(.5,noise(floor(grid)*3.73),fade);
    base=vec3(.715,.701,.670)*(.91+stone*.16+.10*broad+.108*grain);
    base*=1.-fade*.24*tile(grid,.027);
    base*=1.-.12*step(.87,fract(p.x*.125+.5));
    base*=1.+(noise(p*1196.)-.5)*.124*max(0.,1.-dist*.18);
 }else if((t>1.5 && t<2.5) || t>24.5){
    base=mix(vec3(.164,.254,.123),vec3(.651,.598,.317),.5+1.05*broad+grain*.32);
    if(t>24.5)base=base*vec3(.97,1.17,.82)+vec3(.054,.047,.003);
    base*=.926+.21*grain+.29*(texture2D(Grain,fract(p*.021)).g-.5);
    // Daylight on the sloped turf. Flat lawns keep their original palette.
    base*=1.+clamp(dot(N.xz,vec2(-.55,.49)),-.24,.24);
    base+=.036*abs(sin(p.x*.38))*(1.-smoothstep(60.,240.,dist));
    base*=1.+(noise(p*535.)-.5)*.45*max(0.,1.-dist*.145);
 }else if(t>2.5 && t<3.5){
    base=vec3(.303,.305,.312)*(.93+.17*broad+.29*grain);
    base*=1.-.09*pow(abs(sin(uv.x*1.1)),8.);
 }else if(t>3.5 && t<4.5){
    float depth=C.r*7.96875-2.;
    if(depth<-.63) discard;
    // Capillary waves move across the long wind ripples, with their own velocities.
    float clock=View.w;
    float a=texture2D(Grain,fract(p*vec2(.084,.29)+vec2(.011,.035)*clock)).g-.5;
    vec2 across=mat2(.86,.51,-.51,.86)*p;
    float b=texture2D(Grain,fract(across*vec2(.25,1.1)+vec2(.024,-.061)*clock)).g-.5;
    float c=sin(across.y*13.+4.*a+clock*2.7+sin(p.x*2.2+clock));
    vec2 slope=vec2(.11*a-.16*b,.25*a+.21*b+.014*c)*(.24+.76*fade);
    vec2 r=p-Player.xy;
    float foam=0.;
    float crest=0.;
    if(Flow.z>.01){
      float speed=length(Flow.xy);
      vec2 f=Flow.xy/max(.01,speed);
      float back=-dot(r,f);
      float side=abs(dot(r,vec2(-f.y,f.x)));
      float crossWave=side-Flow.w-max(back,0.)*.31;
      float tail=smoothstep(-.6,.19,back)*(1.-smoothstep(.5,2.8+.33*speed,back));
      float wash=exp(-abs(crossWave)*5.8)*tail*min(1.,speed*.8);
      float radial=length(r);
      crest=Flow.z*(wash*sin(crossWave*23.)+.48*sin(radial*17.-clock*6.)*exp(-1.17*radial));
      foam=wash*(.55+.82*b)*Flow.z;
    }
    if(Entry.w>.0){
      float distToRing=length(p-Entry.xy)-Entry.z*(1.58+Entry.w);
      float ring=Entry.w*exp(-1.64*abs(distToRing)-1.65*Entry.z);
      crest+=ring*sin(distToRing*16.);
      foam+=ring*(.72+.61*b);
    }
    vec3 reflected=vec3(.61,.72,.78);
    if(abs(WakeA.x)>.01){
      crest+=.56*(wake(WakeA,p)+wake(WakeB,p)+wake(WakeC,p));
      slope+=crest*vec2(.089,.15);
      vec2 st=.5+.5*clip.xy/clip.z*vec2(1.,-1.);
      vec2 uv=st+slope*vec2(.24,.35)*(.4+.6*fade);
      reflected=texture2D(Reflection,clamp(uv,.001,.999)).rgb;
    }
    vec3 n=normalize(vec3(slope.x,1.,slope.y));
    float fresnel=pow(1.-clamp(dot(n,-ray),0.,1.),4.);
    float column=smoothstep(-.08,3.85,depth+0.13*b);
    vec3 bed=mix(vec3(.38,.39,.268)+.094*grain,vec3(.071,.236,.213)+.06*broad,column);
    base=mix(bed,reflected,(.25+.64*fresnel)*(.48+.52*smoothstep(-.03,.77,depth)));
    float sun=max(0.,dot(reflect(ray,n),normalize(vec3(-1.08,1.,.64))));
    base+=vec3(1.,.91,.74)*(.24*pow(sun,98.)+1.8*pow(sun,870.))*shade;
    base+=vec3(.74,.89,.94)*(.045*a+.064*b+.106*crest+.013*c)*fade;
    base=mix(base,vec3(.83,.948,.94),clamp(foam*(.6+grain),0.,.89));
    base=mix(vec3(.39,.35,.26)+.13*grain,base,smoothstep(-.18,.05,depth+.11*grain));
    shade=mix(shade,1.,.53);
 }else if(t>4.5 && t<5.5){
    vec2 pane=uv*vec2(.71,.88);
    float delta=noise(floor(pane)*4.3);
    vec3 refl=mix(vec3(.09,.16,.19),vec3(.55,.67,.74),smoothstep(-.35,.65,ray.y+delta*.16));
    refl+=.08*broad;
    refl*=.63+.46*delta;
    refl*=1.-.55*tile(pane,.055);
    base=refl+vec3(.10,.06,.03)*step(.85,delta);
 }else if(t>9.5 && t<10.5){
    vec3 n=normalize(N);
    float sun=dot(n,normalize(vec3(-1.08,1.,.64)));
    float rim=pow(1.-clamp(abs(dot(n,ray)),0.,1.),3.);
    float fabric=texture2D(Grain,fract(uv*1.7)).r-.5;
    base*=.79+.32*sun+.09*n.y+.086*fabric;
    base+=rim*vec3(.051,.055,.059);
 }else if(t>23.5){
    // Boxue paving. Retain the individual inlay colours and keep the
    // library's longitudinal joints out of the radial forecourt.
    vec2 grid=p*vec2(1.11,1.67);
    float stone=noise(floor(grid)*2.37)-.5;
    base*=.99+.092*broad+.12*grain+.094*stone*fade;
    base*=1.-fade*.23*tile(grid,.027);
 }else if(t>22.5){
    // The horizontal rail and gasket use local window coordinates, so
    // their ends line up at both the straight and curved Boxue piers.
    vec2 q=fract(ST.xy);
    float part=noise(floor(ST.xy)*5.3+floor(P.xz*.11));
    vec3 bounce=reflect(ray,normalize(N));
    vec3 reflection=mix(vec3(.22,.32,.30),vec3(.57,.72,.8),smoothstep(-.08,.42,bounce.y+.05*broad));
    float rim=pow(1.-abs(dot(ray,normalize(N))),3.);
    base=mix(base*(.73+.55*part),reflection,.135+.34*rim+.12*part);
    base+=vec3(.15,.126,.072)*step(.84,part)*step(.22,q.y);
    base*=.70+.30*smoothstep(.0,.14,min(q.x,1.-q.x));
    base*=1.-.29*smoothstep(.74,1.,q.y);
    float frame=min(min(q.x,1.-q.x),abs(q.y-.68)*1.6);
    base=mix(vec3(.09,.13,.14),base,smoothstep(.013,.028,frame));
 }else if(t>21.5){
    // Orthogonal fretwork in the copper-coloured screen on the east and west walls.
    // Two by two tiles per panel. Curved elbows and crossings share the
    // same mid-edge anchors so the cuts continue over the panel joints.
    vec2 cell=(uv-vec2(-14.75,15.7))/vec2(1.375,39.85/26.);
    vec2 q=fract(cell)-.5;
    float kind=fract(dot(floor(cell),vec2(.347,.713))+.48*sin(dot(floor(cell),vec2(1.6,.9))));
    q.x*=step(.5,kind)*2.-1.;
    vec2 v=abs(q-.5);
    float bend=length(max(v-.30,vec2(0.)))-.20;
    vec2 w=abs(q+.5);
    float other=length(max(w-.30,vec2(0.)))-.20;
    float line=min(abs(bend),abs(other));
    if(fract(kind*2.)>.77) line=min(abs(q.x),abs(q.y));
    if(fract(kind*6.)>.78) line=min(line,abs(abs(q.x)-.32));
    float cut=(1.-smoothstep(.044,.080,line))*(1.-smoothstep(48.,205.,dist));
    base*=1.06+.16*noise(floor(cell))+.08*grain;
    vec3 glass=mix(vec3(.128,.098,.087),vec3(.36,.51,.61),smoothstep(.42,.81,noise(floor(uv*vec2(1.,1.85)))));
    base=mix(base,glass,cut);
 }else if(t>15.5){
    vec3 n=normalize(N);
    float sun=dot(n,normalize(vec3(-1.08,1.,.64)));
    float rim=pow(1.-clamp(abs(dot(n,ray)),0.,1.),3.);
    vec2 local=ST.xy;
    float coat=texture2D(Grain,fract(local*vec2(3.6,1.4))).r-.5;
    if(t>16.5 && t<17.5){
      float bands=cos(109.*local.x+1.25*sin(local.y*28.+local.x*16.));
      base*=1.-smoothstep(.45,.95,bands)*.31;
    }
    if(t>17.5 && t<18.5){
      float line=local.y*142.+.77*sin(local.x*79.)+coat*.33;
      base*=.957+.043*cos(line*6.283);
    }
    if(t>18.5 && t<19.5){
      base=mix(base,vec3(.026,.104,.163),.46+.42*dot(ray,n));
      base+=vec3(.052,.216,.114)*pow(max(.0,sun),5.);
    }
    if(t>19.5 && t<20.5){
      float x=abs(local.x);
      float y=local.y;
      float forehead=cos(435.*(x-.32*y+.002*sin(91.*y)));
      float marks=smoothstep(.27,.91,forehead)*smoothstep(.015,.041,y)*(1.-smoothstep(.028,.049,x));
      float cheek=cos(417.*(y-.34*x+.002*sin(x*107.)));
      marks+=smoothstep(.19,.84,cheek)*smoothstep(.039,.067,x)*(1.-smoothstep(-.012,.014,y));
      base*=1.-marks*.39;
      base=mix(base,vec3(.95,.833,.724),.85*(1.-smoothstep(-.033,.008,y+x*.32)));
    }
    if(t>20.5){
      float band=local.y-.004+.09*local.x;
      base*=1.-.52*(1.-smoothstep(.005,.012,abs(band))) - .37*smoothstep(.032,.053,local.y);
    }
    base*=.814+.284*sun+.093*n.y+.205*coat;
    base+=rim*vec3(.103,.094,.076);
 }else if(t>13.5){
    vec2 bay=uv/vec2(3.6,3.6);
    vec2 q=fract(bay);
    float tint=noise(floor(bay)*9.414);
    vec2 d=abs(q-vec2(.5,.55));
    float pane=(1.-smoothstep(.29,.307,d.x))*(1.-smoothstep(.306,.321,d.y));
    float glass=(.29+tint*.38)*(.71+.42*smoothstep(-.2,.7,ray.y));
    vec3 interior=vec3(.55,.705,.76)*glass;
    interior+=vec3(.12,.106,.083)*step(.86,tint);
    interior*=.53+.47*smoothstep(.21,.34,q.y);
    interior+=.09*step(.485,q.x)*step(q.x,.515);
    base*=.89+.16*noise(floor(bay)*2.34)+.15*broad+.14*grain;
    base*=.91+.09*step(.06,q.y);
    base=mix(base,interior,pane);
 }else if(t>12.5){
    base*=.60+.84*broad+.44*grain+.47*abs(N.y);
 }else if(t>10.5){
    vec3 bounce=reflect(ray,normalize(N));
    vec3 reflection=sky(bounce);
    float fresnel=pow(1.-abs(dot(ray,normalize(N))),3.);
    float value=t>11.5?.33:.104;
    base=mix(base,reflection,value+fresnel*.38);
 }else if(t>6.5 && t<7.5){
    vec2 block=uv*vec2(1.15,2.3);
    base*=.95+.065*noise(floor(block)*3.17)+.16*grain+.1*broad;
    base*=1.-.26*tile(block,.035)*(.33+.67*fade);
 }else if(t>7.5 && t<8.5){
    base*=.84+.52*broad+.32*grain;
 }else{
    base*=1.+.095*grain+.042*broad;
 }
 bool landscaped=(t>1.5 && t<2.5) || (t>23.5 && t<25.5);
 if(P.y<.09 || landscaped){
    vec2 v=p-Player.xy;
    // Player.z is the per-camera dynamic-shadow flag.
    if(Player.z>.5 && (t<9.5 || landscaped)){
      float radius=Player.w<0.?3.:26.;
      vec2 coord=v/(2.*radius)+.5;
      float silhouette=texture2D(Dynamic,coord).r;
      float opacity=(t>3.5 && t<4.5)?.19:1.;
      shade*=1.-silhouette*opacity*(1.-smoothstep(.81*radius,.97*radius,length(v)));
    }
    if(Player.w>0.)base*=1.-.38*exp(-dot(v,v)*1.6/(Player.w+.17));
 }
 vec3 light=mix(vec3(.534,.607,.704),vec3(1.096,1.043,.982),shade);
 if(t>5.5 && t<6.5)light=mix(light,vec3(1.08,1.01,.85),.34);
 vec3 result=base*light;
 float range=dist*mix(1.,.27,smoothstep(18.,200.,View.y));
 float fog=1.-exp(-.00086*range-.0000028*range*range);
 result=mix(vec3(dot(result,vec3(.299,.587,.114))),result,.893);
 result=(result-.38)*1.066+.374;
 result=mix(result,vec3(.86,.872,.865),fog);
 gl_FragColor=vec4(result,1.);
}
