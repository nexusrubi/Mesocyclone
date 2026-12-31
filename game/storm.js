// The supercell is raymarched into a sky panorama a few tiles per frame and cross-faded, so it can be sharp and still cheap.
// The tornado is particles (funnel.js), drawn over it every frame.
import * as T from 'three'; import { Funnel } from './funnel.js';
export const BASE = 450;                                   // cloud base height, metres (scaled down from real life so it fits the map)
// rg/rt = funnel radius at ground/cloud, pw = how late it flares, bend = snaking, deb = debris cloud radius/height
export const TYPES = {
  rope: { name: 'Rope', note: 'Thin and snaking. Small, but it can still be strong.', rg: 4, rt: 13, pw: 1.3, bend: 105, turb: .15, deb: [36, 24], multi: 0, ef: 'EF1', wind: 105, core: 28 },
  cone: { name: 'Cone', note: 'Wide at the cloud, narrow at the ground.', rg: 13, rt: 100, pw: 1.35, bend: 12, turb: .28, deb: [85, 45], multi: 0, ef: 'EF2', wind: 130, core: 50 },
  vee: { name: 'V-shape', note: 'Straight sides, very wide at the cloud base.', rg: 5, rt: 235, pw: 1, bend: 4, turb: .22, deb: [105, 50], multi: 0, ef: 'EF3', wind: 155, core: 65 },
  stove: { name: 'Stovepipe', note: 'Nearly the same width from cloud to ground.', rg: 58, rt: 62, pw: 1, bend: 10, turb: .16, deb: [140, 55], multi: 0, ef: 'EF4', wind: 180, core: 80 },
  wedge: { name: 'Wedge', note: 'Wider than it is tall. The most dangerous to approach.', rg: 170, rt: 520, pw: .85, bend: 6, turb: .3, deb: [300, 80], multi: 0, ef: 'EF5', wind: 215, core: 200 },
};
// NWS supercell families. kind: tower width, flare at the base, striations, rain wrap. rain: offset x z, radius, density
export const STORMS = {
  classic: { name: 'Classic', note: 'Big flat base, striped updraft, rain off to one side.', kind: [1.06, 330, 1, 0], rain: [1450, -1250, 1300, 2.6] },
  lp: { name: 'Low precip', note: 'Skinny corkscrew tower with a flared base and almost no rain.', kind: [.60, 620, 1.9, .15], rain: [1500, -1300, 800, .5] },
  hp: { name: 'High precip', note: 'Heavy rain wraps around it and can hide the tornado.', kind: [1.25, 300, .7, 1], rain: [700, -1200, 1420, 6] },
};
export const SUN = new T.Vector3(-.80, .30, .52).normalize();
function noiseTex() {
  const n = 64, d = new Uint8Array(n * n * n * 2), H = (() => { let a = 1337; return () => { a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; })();
  const f = t => t * t * (3 - 2 * t), acc = new Float32Array(n * n * n), wor = new Float32Array(n * n * n);
  for (const [c, a, s] of [[4, .5, 1], [8, .27, 2], [16, .15, 3], [32, .08, 4]]) {
    const g = new Float32Array(c * c * c); for (let z = 0, i = 0; z < c; z++) for (let y = 0; y < c; y++) for (let x = 0; x < c; x++) g[i++] = H(x, y, z, s);
    const G = (x, y, z) => g[(z % c) * c * c + (y % c) * c + x % c];
    for (let z = 0, i = 0; z < n; z++) for (let y = 0; y < n; y++) for (let x = 0; x < n; x++, i++) { const X = x * c / n, Y = y * c / n, Z = z * c / n, xi = X | 0, yi = Y | 0, zi = Z | 0, u = f(X - xi), v = f(Y - yi), w = f(Z - zi), L = (p, q, t) => p + (q - p) * t;
      acc[i] += a * L(L(L(G(xi, yi, zi), G(xi + 1, yi, zi), u), L(G(xi, yi + 1, zi), G(xi + 1, yi + 1, zi), u), v), L(L(G(xi, yi, zi + 1), G(xi + 1, yi, zi + 1), u), L(G(xi, yi + 1, zi + 1), G(xi + 1, yi + 1, zi + 1), u), v), w); }
  }
  for (const [c, a, s] of [[4, .62, 5], [8, .38, 6]]) {
    const P = []; for (let z = 0; z < c; z++) for (let y = 0; y < c; y++) for (let x = 0; x < c; x++) P.push(H(x, y, z, s), H(x, y, z, s + 20), H(x, y, z, s + 40));
    for (let z = 0, i = 0; z < n; z++) for (let y = 0; y < n; y++) for (let x = 0; x < n; x++, i++) { const X = x * c / n, Y = y * c / n, Z = z * c / n, xi = X | 0, yi = Y | 0, zi = Z | 0; let m = 9;
      for (let k = -1; k < 2; k++) for (let j = -1; j < 2; j++) for (let l = -1; l < 2; l++) { const q = (((zi + k + c) % c) * c * c + ((yi + j + c) % c) * c + (xi + l + c) % c) * 3, dx = xi + l + P[q] - X, dy = yi + j + P[q + 1] - Y, dz = zi + k + P[q + 2] - Z, r = dx * dx + dy * dy + dz * dz; if (r < m) m = r; }
      wor[i] += a * Math.max(0, 1 - Math.sqrt(m)); }
  }
  let mean = 0, dev = 0; for (const w of wor) mean += w / wor.length; for (const w of wor) dev += (w - mean) ** 2 / wor.length; dev = Math.sqrt(dev);
  for (let i = 0; i < acc.length; i++) { d[i * 2] = Math.min(255, Math.max(0, (acc[i] - .5) * 1.7 + .5) * 255); d[i * 2 + 1] = Math.min(255, Math.max(0, (wor[i] - mean) / dev * .21 + .5) * 255); }
  const t = new T.Data3DTexture(d, n, n, n); t.format = T.RGFormat; t.minFilter = t.magFilter = T.LinearFilter; t.wrapS = t.wrapT = t.wrapR = T.RepeatWrapping; t.unpackAlignment = 1; t.needsUpdate = true; return t;
}
// panorama layout: around the horizon left to right, more detail near the horizon than overhead
const DIR = `vec3 panoDir(vec2 u){float el=u.y*u.y*1.6208-.05,a=(u.x-.5)*6.2831853;return vec3(cos(a)*cos(el),sin(el),sin(a)*cos(el));}
vec2 panoUv(vec3 d){return vec2(atan(d.z,d.x)/6.2831853+.5,sqrt(max(asin(clamp(d.y,-1.,1.))+.05,0.)/1.6208));}`;
export const SKY = `
vec3 skyBg(vec3 v){float y=max(v.y,0.),az=dot(normalize(v.xz+1e-5),normalize(sun.xz))*.5+.5;
 vec3 hor=mix(vec3(.62,.68,.70),vec3(1.25,.86,.50),pow(az,2.2)),up=vec3(.13,.27,.47);
 vec3 c=mix(hor,mix(vec3(.42,.56,.68),vec3(.80,.72,.60),az*az*.8),smoothstep(0.,.16,y));c=mix(c,up,smoothstep(.06,.75,y));
 float s=max(dot(v,sun),0.);return c+vec3(1.,.72,.4)*(pow(s,180.)*1.6+pow(s,12.)*.28);}`;
const FRAG = `precision highp float;precision highp sampler3D;
in vec2 vUv;out vec4 o;uniform sampler3D N;uniform vec3 cam,sun,C;uniform float time,steps,seed,spin;
uniform vec4 shape,form,kind,rainp;   // form: tower, anvil, rain, rotation, each 0..1
${SKY}
const float B=450.;
vec2 n2(vec3 p){return texture(N,p).rg;}
mat2 rot(float a){float c=cos(a),s=sin(a);return mat2(c,-s,s,c);}
float smin(float a,float b,float k){float h=max(k-abs(a-b),0.)/k;return min(a,b)-h*h*k*.25;}
float cloud(vec3 w){
 vec3 p=w-C;float y=p.y;if(y<150.)return 190.-y;float top=mix(900.,3620.,form.x),gr=mix(.42,1.,form.x),rt=form.w;
 vec2 lean=vec2(.13,-.06)*max(y-B,0.);vec2 q=p.xz-lean;float r=length(q),a=atan(q.y,q.x);
 // laminar, striped lower tower once it rotates; boiling cauliflower above
 float low=(1.-smoothstep(1150.,1750.,y))*max(rt,1.-smoothstep(B,B+260.,y));
 float R=(1240.-180.*smoothstep(B,1050.,y)+330.*smoothstep(1100.,2100.,y)+900.*smoothstep(2500.,3400.,y)*form.y)*kind.x*gr*mix(.45,1.,smoothstep(top+80.,top-900.,y))+kind.y*gr*exp(-max(y-B,0.)/210.);
 float hx=y*.030+a+spin*2.5;float bands=sin(hx+.7*sin(hx))*58.+sin(y*.058-a*2.+spin*4.)*22.;R+=low*rt*kind.z*bands;
 vec3 sp=vec3(rot(spin*low)*q,y);
 vec3 wp=sp.xzy+150.*(n2(sp.zxy*.00031).xyx-.5);vec2 n=n2(wp*.00023+seed),m=n2(wp.zxy*.00083+.3),n4=n2(wp.yzx*.0031+.7);float n5=n2(wp*.0093+.2).y-.5;
 float d=max(r-R,max(B-y,y-top))*.8;
 d-=mix((720.*(n.y-.26)+230.*(m.y-.40))*mix(.6,1.,form.x)+95.*(n4.y-.5)+34.*n5,70.*(m.x-.5)+90.*(n.x-.5)+16.*(n4.x-.5)+7.*n5,low);
 // anvil, blown downwind
 if(form.y>.02){vec3 e=p-vec3(1900.*form.y,3330.,-1900.*form.y);float un=smoothstep(3400.,3000.,y);vec3 ar=vec3(5600.,250.,3000.)*mix(.25,1.,form.y);float len=length(e/ar);
 vec2 an=n2(vec3(p.x*.00016,y*.0007,p.z*.00030)+.6);float av=(len-1.)*ar.y*1.1-(an.x-.05)*230.*(1.-.55*un)-un*24.*n2(vec3(p.x,y*.6,p.z)*.0013).y;d=smin(d,av,520.);}
 // rain-free base running out over the rain core and the flanking line
 vec3 f=p-vec3(900.*gr,B+230.,-500.*gr);float fr=length(f.xz/(vec2(1600.,1180.)*gr*mix(1.,kind.x,.6)));float bs=max((fr-1.)*900.,max(-f.y-230.,f.y-(330.*(1.-fr*.75))));bs-=(n.x-.45)*420.*smoothstep(-230.,60.,f.y)+(m.y-.3)*190.*smoothstep(-230.,0.,f.y)+(m.x-.5)*60.+(n4.x-.5)*26.;d=smin(d,bs,420.);
 vec3 g=p-vec3(-1900.*gr,B+130.,350.);float tw=1.-length(g.xz/vec2(1500.*gr,420.));float fk=max(-tw*380.,max(B-y,y-(B+260.+900.*max(0.,tw)*n.y*(1.+g.x/1500.))))-m.y*90.-30.*n5;d=smin(d,fk,130.);
 // shelf cloud on the rain side of a high precip storm: two stacked ragged plates
 if(kind.w>.3){float sr=length((p.xz-vec2(500.,-300.))/vec2(1.,.85)),pl=430.-70.*step(y,392.);float ar2=smoothstep(-.1,.5,dot(normalize(p.xz+1.),vec2(.55,.83)));float sh=max(abs(sr-1750.-(y-330.)*1.1)-pl*.42,max(330.-y,y-600.))+700.*(1.-ar2*form.z);d=smin(d,sh-(n4.x-.5)*70.-(m.x-.5)*70.,90.);}
 // rotating wall cloud and tail cloud, lowering as the rotation tightens
 if(rt>.3){float g1=smoothstep(.45,1.,rt),lo=mix(470.,250.,g1);vec2 wq=rot(spin*6.)*p.xz;vec2 wn=n2(vec3(wq*.0024,y*.004));float wr=length(p.xz);float wb=max(wr*(1.+.22*sin(atan(wq.y,wq.x)*2.+.6))-(290.+(y-240.)*.55+shape.y*.8)*mix(.6,1.,g1),max(lo+wr*.05-y,y-620.));d=smin(d,wb-(wn.x-.45)*95.*g1-(wn.y-.4)*60.*g1-(n4.y-.5)*60.-n5*26.,80.);
 vec3 tc=p-vec3(620.,mix(500.,345.,g1),-150.);float tl=length(tc/vec3(520.,46.,120.));d=smin(d,(tl-1.)*46.-(wn.x-.45)*60.-(m.y-.4)*40.,80.);}
 return d;}
${DIR}
void main(){
 vec3 rd=panoDir(vUv),ro=cam;float tm=1e6;
 vec3 bg=skyBg(rd);{vec2 cp=rd.xz/(max(rd.y,0.)+.12);float c=n2(vec3(cp*.10+time*.0006,.2)).x*n2(vec3(cp*vec2(.32,.14),.7)).x;bg=mix(bg,mix(vec3(.85,.88,.92),vec3(1.2,.95,.72),pow(max(dot(rd,sun),0.),2.)),smoothstep(.22,.52,c)*.45*smoothstep(.02,.2,rd.y));}
 bg*=mix(1.,.62,form.x);float under=smoothstep(2600.,700.,length(cam.xz-C.xz));bg=mix(bg,bg*vec3(.42,.52,.50),under*form.x);
 // rain core: soft vertical cylinder, solved exactly
 vec2 rc=C.xz+rainp.xy;vec2 ox=ro.xz-rc;float RR=rainp.z,qa=dot(rd.xz,rd.xz)+1e-6,qb=dot(ox,rd.xz),disc=qb*qb-qa*(dot(ox,ox)-RR*RR);float tR=1e9,aR=0.;
 if(disc>0.&&form.z>.01){float s=sqrt(disc),t0=max((-qb-s)/qa,0.),t1=min((-qb+s)/qa,tm);if(rd.y>0.)t1=min(t1,(520.-ro.y)/rd.y);if(t1>t0){tR=t0;vec3 e=ro+rd*(t0+(t1-t0)*.3);float st=n2(vec3(e.x*.0011+e.z*.0009,e.y*.0003,time*.004)).x;float bb=1.-(qb*qb/qa>dot(ox,ox)?0.:(dot(ox,ox)-qb*qb/qa)/(RR*RR));aR=1.-exp(-(t1-t0)*.0017*form.z*rainp.w*(.35+st*1.5)*bb*bb);}}
 float dith=.5;
 float t=2.+dith*6.,Tr=1.;vec3 L=vec3(0.);bool rain=false;float tEnd=min(tm,19000.);
 vec3 gl=mix(vec3(.60,.66,.66),vec3(1.1,.80,.52),.45);
 for(int i=0;i<130;i++){if(float(i)>=steps||t>tEnd||Tr<.015)break;
  if(!rain&&t>tR){rain=true;vec3 c=mix(vec3(.10,.14,.155),vec3(.21,.255,.25),smoothstep(500.,0.,(ro+rd*t).y))*mix(.8,.5,kind.w);L+=Tr*aR*c;Tr*=1.-aR;}
  vec3 p=ro+rd*t;if(p.y<-20.||(p.y>4100.&&rd.y>0.))break;
  float dc=cloud(p);
  if(dc<0.){float st=clamp(30.+t*.012,30.,95.);float a=1.-exp(-min(-dc*.00035+.0035,.022)*st);float hl=130.+130.*smoothstep(900.,1800.,p.y);float dl=cloud(p+sun*hl);float lam=clamp((dl-dc)/hl*.86+.12,0.,1.);float yy=p.y;
   float open=smoothstep(380.,1200.,yy);vec3 amb=mix(vec3(.060,.082,.086),vec3(.150,.205,.285),open*.75+.25*smoothstep(1500.,3400.,yy));
   vec3 warm=mix(vec3(1.10,.56,.27),vec3(1.22,.84,.53),smoothstep(700.,3000.,yy));vec3 c=amb*(.42+.55*lam)+warm*mix(1.,.66,form.x)*pow(lam,1.7)*mix(.10,.72,open)*smoothstep(430.,620.,yy);c*=mix(.62,1.,smoothstep(330.,440.,yy))*mix(1.95,1.,smoothstep(470.,640.,yy));
   c=mix(mix(bg,vec3(.55,.62,.68),.4),c,exp(-t*.000040));L+=Tr*a*c;Tr*=1.-a;t+=st;continue;}
  t+=max(dc*.72,3.+t*.0035);}
 if(!rain&&tR<tEnd){L+=Tr*aR*vec3(.20,.25,.27);Tr*=1.-aR;}
 o=vec4(L+Tr*bg,1.-Tr);}`;
const VERT = 'out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,1.,1.);}';
export class Storm {
  constructor(renderer, quality = 1) {
    this.r = renderer; const N = { value: noiseTex() }, V4 = (...a) => ({ value: new T.Vector4(...a) });
    // live values; the panorama works from a copy taken when each repaint starts
    const U = this.u = { N, tDepth: { value: null }, iP: { value: new T.Matrix4() }, iV: { value: new T.Matrix4() }, cam: { value: new T.Vector3() }, sun: { value: SUN }, C: { value: new T.Vector3() }, gnd: { value: new T.Vector2() }, time: { value: 0 }, flash: { value: 0 }, touch: { value: 1 }, power: { value: 1 }, spin: { value: 0 }, seed: { value: .1 }, shape: V4(), look: V4(), form: V4(1, 1, 1, 1), kind: V4(1, 520, 1, 0), rainp: V4(1500, -1350, 1250, 1), fl: { value: new T.Vector2() } };
    this.live = ['cam', 'C', 'time', 'spin', 'seed', 'shape', 'form', 'kind', 'rainp']; const B = this.b = { N, sun: U.sun, steps: { value: 100 } }; for (const k of this.live) B[k] = { value: U[k].value.clone?.() ?? U[k].value };
    const tri = new T.BufferGeometry().setAttribute('position', new T.Float32BufferAttribute([-1, -1, 0, 3, -1, 0, -1, 3, 0], 3)), mk = (f, u) => { const m = new T.Mesh(tri, new T.ShaderMaterial({ glslVersion: T.GLSL3, vertexShader: VERT, fragmentShader: f, uniforms: u, depthTest: false, depthWrite: false })); m.frustumCulled = false; const s = new T.Scene(); s.add(m); return s; };
    this.pass = mk(FRAG, B); this.cam0 = new T.Camera(); this.funnel = new Funnel(quality); this.funnel.attach(U);
    const o = { type: T.HalfFloatType, minFilter: T.LinearFilter, magFilter: T.LinearFilter };
    this.scene = new T.WebGLRenderTarget(4, 4, { ...o, samples: 4, depthTexture: new T.DepthTexture(4, 4, T.UnsignedIntType) }); this.puffs = new T.WebGLRenderTarget(4, 4, o); this.puffScale = 1;
    this.sky = [0, 1, 2].map(() => { const t = new T.WebGLRenderTarget(4, 4, { ...o, wrapS: T.RepeatWrapping, depthBuffer: false }); t.from = new T.Vector3(); t.at = new T.Vector3(); return t; }); this.show = [0, 1]; this.tile = 0; this.tiles = [6, 4]; this.fresh = true;
    U.tDepth.value = this.scene.depthTexture;
    this.f = { a: { value: this.scene.texture }, p: { value: this.puffs.texture }, s0: { value: null }, s1: { value: null }, o0: { value: new T.Vector3() }, o1: { value: new T.Vector3() }, fade: { value: 1 }, iP: U.iP, iV: U.iV, cam: U.cam, C: U.C, fl: U.fl, flash: U.flash, N, dust: { value: 0 }, expo: { value: 1 }, time: U.time, black: { value: 0 }, ao: { value: 0 }, dt: { value: this.scene.depthTexture }, P: { value: new T.Matrix4() }, sun: U.sun };
    this.final = mk(`precision highp float;precision highp sampler3D;in vec2 vUv;out vec4 o;uniform sampler2D a,p,s0,s1;uniform sampler3D N;uniform mat4 iP,iV;uniform vec3 cam,C,o0,o1;uniform vec2 fl;uniform float fade,flash,dust,expo,time,black,ao;uniform sampler2D dt;uniform mat4 P;uniform vec3 sun;
vec3 vpos(vec2 u){vec4 h=iP*vec4(vec3(u,texture(dt,u).r)*2.-1.,1.);return h.xyz/h.w;}
// darkens corners and the ground under things, the way soft sky light does
float occ(vec2 u){float z=texture(dt,u).r;if(z>.99999)return 1.;vec3 p=vpos(u);float dist=-p.z;if(dist>140.)return 1.;vec2 px=1./vec2(textureSize(dt,0));vec3 l=vpos(u-vec2(px.x,0.)),r=vpos(u+vec2(px.x,0.)),d=vpos(u-vec2(0.,px.y)),t=vpos(u+vec2(0.,px.y));vec3 dx=abs(r.z-p.z)<abs(p.z-l.z)?r-p:p-l,dy=abs(t.z-p.z)<abs(p.z-d.z)?t-p:p-d;vec3 n=normalize(cross(dx,dy));float a=fract(52.9829*fract(dot(gl_FragCoord.xy,vec2(.06711,.00584))))*6.283,s=0.;const float K=12.;
 for(float i=0.;i<K;i++){float w=(i+.5)/K,rad=mix(.12,1.7,w*w)*(1.+dist*.03);vec2 o=vec2(cos(a+i*2.4),sin(a+i*2.4))*rad*vec2(P[0][0],P[1][1])*.5/dist;vec3 q=vpos(u+clamp(o,-.2,.2))-p;float m=length(q);s+=max(dot(q,n)/max(m,.001)-.14,0.)*smoothstep(rad*2.4,rad*.6,m);}
 return mix(clamp(1.-s/K*2.3,.18,1.),1.,smoothstep(80.,140.,dist));}
${DIR}
vec4 soft(sampler2D m,vec2 u){vec2 e=.8/vec2(textureSize(m,0));return .25*(texture(m,u+e*vec2(1.,.4))+texture(m,u+e*vec2(-.4,1.))+texture(m,u+e*vec2(-1.,-.4))+texture(m,u+e*vec2(.4,-1.)));}
vec3 aces(vec3 x){return clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),0.,1.);}
void main(){vec4 s=texture(a,vUv);vec3 sky=vec3(0.);if(ao>.5&&s.a>.5)s.rgb*=mix(vec3(occ(vUv)),vec3(1.),.10*s.rgb);
 if(s.a<.999){vec4 h=iP*vec4(vUv*2.-1.,1.,1.);vec3 rd=normalize((iV*vec4(normalize(h.xyz/h.w),0.)).xyz);float t=clamp((440.-cam.y)/max(rd.y,.012),500.,9000.);
  // shift the lookup for how far you and the storm moved since it was painted, and add fine billows the panorama is too coarse to hold
  vec3 wp=rd*t+cam-C;float det=texture(N,wp*.0061).g-.5,de2=texture(N,wp*.017+.3).g-.5;
  vec2 u0=panoUv(normalize(rd*t+o0)),u1=panoUv(normalize(rd*t+o1));vec4 k=mix(soft(s0,u0),soft(s1,u1),fade);
  sky=k.rgb*(1.+k.a*(det*.16+de2*.10));
  vec3 fd=normalize(C+vec3(fl.x,1500.,fl.y)-cam);sky+=flash*k.a*pow(max(dot(rd,fd),0.),6.)*vec3(.9,1.05,1.35)*(.35+k.rgb*2.2)*(1.+det*1.4);}
 vec4 f=texture(p,vUv);vec3 c=(s.rgb+sky*(1.-s.a))*f.a+f.rgb;c=mix(c,vec3(.27,.215,.155),dust);vec2 q=vUv-.5;c*=1.-dot(q,q)*.5;// grade: filmic curve, cool green shadows, warm highlights
 c=aces(c*expo*1.06);float l=dot(c,vec3(.2126,.7152,.0722));c=mix(vec3(l),c,1.14);c*=mix(vec3(.86,1.02,1.03),vec3(1.07,1.,.90),smoothstep(.02,.62,l));c=pow(max(c,0.),vec3(1./2.2));c=mix(c,c*c*(3.-2.*c),.34);c+=(fract(sin(dot(gl_FragCoord.xy+time,vec2(12.98,78.2)))*43758.5)-.5)*.012;o=vec4(c*(1.-black),1.);}`, this.f);
  }
  quality(pw, ph, steps, tx, ty, puff) { this.b.steps.value = steps; this.puffScale = puff; if (this.sky[0].width !== pw || this.sky[0].height !== ph) { for (const t of this.sky) t.setSize(pw, ph); this.fresh = true; } this.tiles = [tx, ty]; this.tile = 0; }
  size(w, h) { this.scene.setSize(w, h); this.puffs.setSize(Math.max(2, Math.round(w * this.puffScale)), Math.max(2, Math.round(h * this.puffScale))); }
  setType(t) { this.u.shape.value.set(t.rg, t.rt, t.pw, t.bend); this.u.look.value.set(t.turb, t.deb[0], t.deb[1], 0); }
  setStorm(k) { this.u.kind.value.set(...k.kind); this.u.rainp.value.set(...k.rain); }
  // light and reflections for the whole world, taken from the sky as it looks right now
  light(pmrem) {
    if (!this.envS) { this.envU = { s0: { value: null }, sun: { value: SUN } }; this.envS = new T.Scene(); this.envS.add(new T.Mesh(new T.SphereGeometry(10, 48, 24), new T.ShaderMaterial({ side: T.BackSide, uniforms: this.envU, vertexShader: 'varying vec3 d;void main(){d=position;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}', fragmentShader: `varying vec3 d;uniform sampler2D s0;uniform vec3 sun;${DIR}void main(){vec3 v=normalize(d);vec3 up=texture2D(s0,panoUv(normalize(vec3(v.x,max(v.y,.02),v.z)))).rgb;vec3 g=vec3(.085,.090,.045)*(texture2D(s0,vec2(.5,.8)).rgb+texture2D(s0,vec2(.1,.6)).rgb+.25);gl_FragColor=vec4(mix(g,up,smoothstep(-.03,.02,v.y)),1.);}` }))); }
    this.envU.s0.value = this.sky[this.show[1]].texture; const r = this.r, ac = r.autoClear; r.autoClear = true; const old = this.env; this.env = pmrem.fromScene(this.envS, 0, .1, 100); r.autoClear = ac; r.setRenderTarget(null); old?.dispose(); return this.env.texture;
  }
  repaint() { this.fresh = true; this.tile = 0; }            // start over, for a jump to a different storm
  paint(n = 1) {                                             // paints n tiles of the hidden sky, then swaps it in
    const r = this.r, [tx, ty] = this.tiles, B = this.b, U = this.u;
    for (let i = 0; i < n; i++) {
      const id = [0, 1, 2].find(k => !this.show.includes(k)), t = this.sky[id]; if (!this.tile) { for (const k of this.live) { const v = U[k].value; if (v.clone) B[k].value.copy(v); else B[k].value = v; } t.from.copy(U.cam.value); t.at.copy(U.C.value); }
      const x = this.tile % tx, y = this.tile / tx | 0, W = Math.ceil(t.width / tx), H = Math.ceil(t.height / ty); t.scissorTest = true; t.scissor.set(x * W, y * H, W, H); r.setRenderTarget(t); r.render(this.pass, this.cam0);
      if (++this.tile >= tx * ty) { this.tile = 0; this.show = this.fresh ? [id, id] : [this.show[1], id]; this.fresh = false; this.swapped = true; }
    }
  }
  render(scene, cam, time) {
    const U = this.u, r = this.r, F = this.f; U.time.value = time; cam.updateMatrixWorld(); U.iP.value.copy(cam.projectionMatrixInverse); F.P.value.copy(cam.projectionMatrix); U.iV.value.copy(cam.matrixWorld); U.cam.value.setFromMatrixPosition(cam.matrixWorld); const ac = r.autoClear; r.autoClear = false;
    this.paint(this.fresh ? 2 : 1); const [a, b] = this.show.map(i => this.sky[i]), rel = (t, o) => o.copy(U.cam.value).sub(t.from).sub(U.C.value).add(t.at); F.s0.value = a.texture; F.s1.value = b.texture; rel(a, F.o0.value); rel(b, F.o1.value); F.fade.value = T.MathUtils.smoothstep(this.tile / (this.tiles[0] * this.tiles[1]), 0, 1);
    r.setRenderTarget(this.scene); r.setClearColor(0, 0); r.clear(); r.render(scene, cam); r.setRenderTarget(this.puffs); r.setClearColor(0, 1); r.clear(); this.funnel.render(r, cam, U.C.value, this.puffs.width, this.puffs.height, this.cam0); r.setRenderTarget(null); r.render(this.final, this.cam0); r.autoClear = ac;
  }
}
