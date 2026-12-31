// The tornado as particles: every puff is carried by the wind (inflow, spin, updraft) and lit by the sun.
import * as T from 'three';
const BASE = 450;                                         // same as storm.js
function puffTex() {                                       // 2x2 atlas: alpha = wispy smoke, rg = bump normal
  const S = 256, H = S / 2, h = new Float32Array(S * S); let a = 99; const R = () => (a = Math.imul(a, 48271) >>> 0, (a % 65536) / 65536), P = 32, g = Array.from({ length: P * P }, R), sm = t => t * t * (3 - 2 * t);
  const n = (x, y) => { const X = Math.floor(x), Y = Math.floor(y), u = sm(x - X), v = sm(y - Y), G = (i, j) => g[((j % P + P) % P) * P + (i % P + P) % P]; return (G(X, Y) * (1 - u) + G(X + 1, Y) * u) * (1 - v) + (G(X, Y + 1) * (1 - u) + G(X + 1, Y + 1) * u) * v; };
  const fb = (x, y) => n(x, y) * .5 + n(x * 2.1 + 5, y * 2.1) * .27 + n(x * 4.3, y * 4.3 + 9) * .15 + n(x * 8.7 + 3, y * 8.7) * .08;
  for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) { const ox = x >= H, oy = y >= H, u = (x % H + .5) / H * 2 - 1, v = (y % H + .5) / H * 2 - 1, k = ox * 7.3 + oy * 13.1, w = fb(u * 1.6 + k, v * 1.6 + k), r = Math.hypot(u, v) + (w - .5) * .85; h[y * S + x] = Math.max(0, 1 - r) ** 1.15 * (.35 + 1.25 * fb(u * 3 + k + 4, v * 3 + k)) * Math.min(1, (1 - Math.max(Math.abs(u), Math.abs(v))) * 7); }
  const d = new Uint8Array(S * S * 4), c = v => Math.max(0, Math.min(255, v)); for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) { const i = y * S + x, q = (X, Y) => h[Math.min(S - 1, Math.max(0, Y)) * S + Math.min(S - 1, Math.max(0, X))]; d[i * 4] = c(128 + (q(x - 3, y) - q(x + 3, y)) * 420); d[i * 4 + 1] = c(128 + (q(x, y - 3) - q(x, y + 3)) * 420); d[i * 4 + 2] = 255; d[i * 4 + 3] = c(h[i] * 290); }
  const t = new T.DataTexture(d, S, S); t.minFilter = T.LinearMipmapLinearFilter; t.magFilter = T.LinearFilter; t.generateMipmaps = true; t.needsUpdate = true; return t;
}
const VERT = `precision highp float;
in vec3 position;in vec4 seed;in float kind;uniform mat4 V,P;uniform vec3 cam,sun;uniform vec2 gnd,top;uniform float time,touch,slab,power,spin;uniform vec4 form;uniform vec4 shape,look;
out vec2 vU,vQ;out vec3 vN,vX,vY,vCol;out float vA,vD,vK;
const vec3 CL=vec3(.036,.049,.056);const float H=415.;const float B=${BASE}.;
vec2 axis(float k){float b=shape.w*k*(1.-k)*4.;return mix(gnd,top,k*k*(3.-2.*k))+b*vec2(sin(k*5.2+time*.22+.9),cos(k*3.9-time*.17));}
float rad(float k){return mix(shape.x,shape.y,pow(k,shape.z))+(shape.y*.10+16.)*pow(smoothstep(.74,1.,k),2.);}
void main(){
 float s1=seed.x,s2=seed.y,s3=seed.z,s4=seed.w;vec3 p,vel;float size,a;vec3 col;vec2 out2;float bump=.55;
 float mr=shape.x+shape.y*.3;
 if(kind<.5){ // condensation funnel: climbs the vortex wall
  float life=mix(9.,15.,s4);float ph=fract(s1+time/life);float k=ph;float R=rad(k)*(1.-.30*s2*s2);
  float spin=clamp(75./(mr+14.),.42,3.);float an=s3*6.2832-ph*life*spin-k*1.4;vec2 c=axis(k);
  if(look.w>.5){float i=floor(s2*5.);float o=mix(95.,66.,k)*(.72+.32*sin(i*2.7+time*.5));float ca=i*1.2566-time*.95-k*1.6+sin(i*4.+time*.3)*.25;c+=vec2(cos(ca),sin(ca))*o;R=(shape.x*(.7+.6*fract(i*.618+.2)))*(.55+1.3*k*k)+26.*pow(smoothstep(.62,1.,k),2.);}
  // slow waves and torn edges, so the wall never looks like a solid tube
  R*=1.+look.x*.16*sin(an*2.+k*3.+time*.5)+look.x*.22*sin(k*13.-time*.7+s3*2.)*k;R+=(s4*s4*s4)*look.x*(R*.45+9.);
  out2=vec2(cos(an),sin(an));p=vec3(c.x+out2.x*R,k*H,c.y+out2.y*R);vel=vec3(out2.y,.35,-out2.x);
  size=clamp(R*mix(.08,.22,s4)+2.6,3.,30.);float cut=1.-touch;a=.24*(1.-.5*s4*s4)*smoothstep(cut-.02,cut+.10,k)*smoothstep(1.,.84,k);
  col=mix(CL*1.2,CL,smoothstep(.2,.9,k))*(1.+.22*(s1-.5));col=mix(col,vec3(.078,.066,.052),smoothstep(look.z*2.,0.,p.y)*.6);
 }else if(kind<1.5){ // debris cloud: flung out, lifted, falling back
  float life=mix(3.5,8.,s4);float ph=fract(s1+time/life);float r0=look.y*mix(.35,1.05,s2);float r=max(shape.x*.8,8.)+r0*(.25+.75*sin(ph*2.2));float y=look.z*mix(.10,1.9,s4*s4*s4)*sin(ph*3.0)*(1.1-.6*r/(look.y*1.3));
  float an=s3*6.2832-ph*life*clamp(62./(r*.55+16.),.35,2.6);out2=vec2(cos(an),sin(an));p=vec3(gnd.x+out2.x*r,max(y,1.)+2.,gnd.y+out2.y*r);vel=vec3(out2.y,.2,-out2.x);
  size=mix(.04,.12,s3)*look.y*(.6+.7*ph)+3.;a=.17*(.25+.75*smoothstep(-.4,.8,sin(an*3.+s4*4.+r*.05)))*smoothstep(0.,.15,ph)*smoothstep(1.,.55,ph)*power;col=mix(vec3(.098,.080,.060),vec3(.062,.055,.046),s4);bump=.8;
 }else if(kind<2.5){ // wall cloud: ragged lowered ring turning under the base
  float R=(175.+shape.y*.8)*mix(.25,1.25,sqrt(s2));float an=s3*6.2832-spin*9.*(1.4-.5*s2);out2=vec2(cos(an),sin(an));float lob=.5+.5*sin(an*2.+time*.16+1.);
  float drop=mix(150.,45.,s2*s2)*(.7+.45*lob);float y=248.+s2*48.+40.*(s4-.5)-18.*lob+10.*sin(time*.5+s1*30.);p=vec3(top.x+out2.x*R,y,top.y+out2.y*R*.86);vel=vec3(out2.y,0.,-out2.x);size=mix(11.,30.,s1);a=.15*smoothstep(.75,1.,form.w)*smoothstep(1.25,.8,s2*1.25);col=CL*mix(.80,.98,1.-s4);bump=.6;
 }else if(kind<3.5){ // scud torn off the ground and pulled up into the wall cloud
  float life=mix(14.,24.,s4);float ph=fract(s1+time/life);float r=mix(520.,120.,ph)+shape.y*.5;float an=s3*6.2832-time*.10-ph*2.6;out2=vec2(cos(an),sin(an));p=vec3(top.x+out2.x*r,mix(150.,300.,ph*ph)+s2*40.,top.y+out2.y*r);vel=vec3(out2.y,.25,-out2.x);size=mix(10.,30.,s2);a=.14*sin(ph*3.14159)*smoothstep(.5,.95,form.w);col=CL*1.1;
 }else if(kind<4.5){ // inflow dust racing along the ground
  float life=mix(5.,10.,s4);float ph=fract(s1+time/life);float r=mix(look.y*3.2+160.,look.y*.55,ph);float an=s3*6.2832-ph*2.3-time*.05;out2=vec2(cos(an),sin(an));p=vec3(gnd.x+out2.x*r,3.+s2*12.,gnd.y+out2.y*r);vel=vec3(out2.y*.8-out2.x*.6,0.,-out2.x*.8-out2.y*.6);size=mix(10.,30.,s2);a=.07*sin(ph*3.14159)*power;col=vec3(.090,.078,.060);
 }else{ // solid debris: boards, branches, sheet metal
  float life=mix(4.,11.,s4);float ph=fract(s1+time/life);float r=shape.x+look.y*mix(.15,.95,s2);float an=s3*6.2832-ph*life*clamp(75./(r*.6+14.),.5,3.);out2=vec2(cos(an),sin(an));p=vec3(gnd.x+out2.x*r,(look.z*2.6*s4+20.)*sin(ph*3.)+3.,gnd.y+out2.y*r);vel=vec3(out2.y,.4*cos(ph*3.),-out2.x);size=mix(.5,1.5,s2*s2)*(.4+.6*abs(sin(time*7.*s3+s1*20.)));a=power;col=vec3(.030,.026,.022);
 }
 vec4 v=V*vec4(p,1.);float mid=(V*vec4(gnd.x,p.y,gnd.y,1.)).z;float rr=max(length(p.xz-(kind>1.5&&kind<3.5?top:gnd)),1.);float rel=(v.z-mid)/max(rr,40.);float sl=floor(clamp(rel*.5+.5,0.,.999)*4.);
 vec3 vv=mat3(V)*vel;vec2 dir=normalize(vv.xy+vec2(1e-4,0.));float st=kind>4.5?1.6:1.+.35*length(vv.xy)*(kind<.5||kind>3.5?1.:.45);vec2 q=position.xy;
 vec2 off=(dir*q.x*st+vec2(-dir.y,dir.x)*q.y)*size;v.xy+=off;gl_Position=P*v;if(sl!=slab)gl_Position=vec4(2.,2.,2.,1.);
 vD=-v.z;vK=kind;float ce=floor(s1*3.999);vec2 cell=vec2(mod(ce,2.),floor(ce*.5));vU=(cell+q*.488+.5)*.5;vQ=q;vA=a*smoothstep(1.,12.,vD);
 vec3 N=normalize(vec3(out2.x,.12,out2.y));mat3 iV3=transpose(mat3(V));vN=N;vX=iV3*vec3(dir,0.)*bump;vY=iV3*vec3(-dir.y,dir.x,0.)*bump;vCol=col;}`;
const FRAG = `precision highp float;in vec2 vU,vQ;in vec3 vN,vX,vY,vCol;in float vA,vD,vK;out vec4 o;uniform sampler2D map,tDepth;uniform mat4 iP;uniform vec2 res;uniform vec3 sun,sky;uniform float flash;
void main(){float a;vec3 n;if(vK>4.5){a=vA*step(abs(vQ.y),.35);n=vN;}else{vec4 t=texture(map,vU);a=t.a*vA;n=normalize(vN+vX*(t.r-.5)*.5+vY*(t.g-.5)*.5);}
 vec2 uv=gl_FragCoord.xy/res;float z=texture(tDepth,uv).r;if(z<1.){vec4 p=iP*vec4(vec3(uv,z)*2.-1.,1.);a*=smoothstep(0.,vK>4.5?1.:14.,-p.z/p.w-vD);}
 if(a<.004)discard;float l=dot(n,sun)*.5+.5;l*=l;vec3 c=vCol*(vec3(.62)*(.9+.2*n.y)+vec3(.52,.48,.43)*l);c+=vCol*flash*3.;
 c=mix(c,sky,1.-exp(-vD*.00004));o=vec4(c*a,a);}`;
export class Funnel {
  constructor(quality = 1) {
    const counts = [15000, 4800, 2200, 320, 700, 300].map(n => Math.round(n * quality)), n = counts.reduce((a, b) => a + b), g = new T.InstancedBufferGeometry(), s = new Float32Array(n * 4), k = new Float32Array(n); let a = 7, i = 0;
    const R = () => { a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
    const ids = counts.flatMap((c, j) => Array(c).fill(j)); for (let j = n - 1; j > 0; j--) { const r = Math.floor(R() * (j + 1));[ids[j], ids[r]] = [ids[r], ids[j]]; }
    ids.sort((x, y) => (x === 2 ? 0 : 1) - (y === 2 ? 0 : 1)); for (const id of ids) { k[i] = id; for (let j = 0; j < 4; j++) s[i * 4 + j] = R(); i++; }
    g.setAttribute('position', new T.Float32BufferAttribute([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0], 3)); g.setIndex([0, 1, 2, 0, 2, 3]); g.setAttribute('seed', new T.InstancedBufferAttribute(s, 4)); g.setAttribute('kind', new T.InstancedBufferAttribute(k, 1)); g.instanceCount = n;
    this.u = { V: { value: new T.Matrix4() }, P: { value: new T.Matrix4() }, top: { value: new T.Vector2() }, slab: { value: 0 }, map: { value: puffTex() }, res: { value: new T.Vector2() }, sky: { value: new T.Color(.42, .47, .46) } };
    this.geo = g; this.scene = new T.Scene();
  }
  attach(U) {                                              // shares the storm's uniforms
    Object.assign(this.u, { gnd: U.gnd, time: U.time, touch: U.touch, shape: U.shape, look: U.look, power: U.power, spin: U.spin, form: U.form, cam: U.cam, sun: U.sun, tDepth: U.tDepth, iP: U.iP, flash: U.flash });
    const m = this.mesh = new T.Mesh(this.geo, new T.RawShaderMaterial({ glslVersion: T.GLSL3, vertexShader: VERT, fragmentShader: FRAG, uniforms: this.u, transparent: true, depthTest: false, depthWrite: false, side: T.DoubleSide, blending: T.CustomBlending, blendSrc: T.OneFactor, blendDst: T.OneMinusSrcAlphaFactor, blendSrcAlpha: T.ZeroFactor, blendDstAlpha: T.OneMinusSrcAlphaFactor })); m.frustumCulled = false; this.scene.add(m);
  }
  render(r, cam, C, w, h, dummy) { const u = this.u; u.V.value.copy(cam.matrixWorldInverse); u.P.value.copy(cam.projectionMatrix); u.top.value.set(C.x, C.z); u.res.value.set(w, h); const ac = r.autoClear; r.autoClear = false; for (let s = 0; s < 4; s++) { u.slab.value = s; this.mesh.material.uniformsNeedUpdate = true; r.render(this.scene, dummy); } r.autoClear = ac; }
}
