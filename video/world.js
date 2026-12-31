// Storm sky, farmland, grass, wind streaks and the 3D tornado.
import * as T from 'three'; import { height, roadDist, ROAD_GAP } from '../terrain.js';
const NOISE = `float h3(vec3 p){p=fract(p*.3183+.1);p*=17.;return fract(p.x*p.y*p.z*(p.x+p.y+p.z));}
float n3(vec3 x){vec3 i=floor(x),f=fract(x);f=f*f*(3.-2.*f);return mix(mix(mix(h3(i),h3(i+vec3(1,0,0)),f.x),mix(h3(i+vec3(0,1,0)),h3(i+vec3(1,1,0)),f.x),f.y),mix(mix(h3(i+vec3(0,0,1)),h3(i+vec3(1,0,1)),f.x),mix(h3(i+vec3(0,1,1)),h3(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fbm(vec3 p){float a=.5,s=0.;for(int i=0;i<4;i++){s+=a*n3(p);p=p*2.03+7.;a*=.5;}return s;}`;
const rnd = (a, b = 0) => { const s = Math.sin(a * 127.1 + b * 311.7) * 43758.5453; return s - Math.floor(s); };
export const SUN = new T.Vector3(.55, .38, .74).normalize(), FOG = new T.Color(0x9aa39a);
export function makeWorld(scene) {
  const U = { time: { value: 0 }, cut: { value: new T.Vector4(0, 0, 0, 0) }, wind: { value: 0 }, dust: { value: 0 } };
  scene.fog = new T.FogExp2(FOG, .0011);
  const sky = new T.Mesh(new T.SphereGeometry(4000, 48, 24), new T.ShaderMaterial({ side: T.BackSide, depthWrite: false, fog: false, uniforms: { ...U, sun: { value: SUN }, fogc: { value: FOG } },
    vertexShader: 'varying vec3 d;void main(){d=normalize(position);gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}',
    fragmentShader: NOISE + `varying vec3 d;uniform float time,dust;uniform vec3 sun,fogc;void main(){vec3 v=normalize(d);float y=max(v.y,0.);vec2 p=v.xz/(y+.16);
      float c=fbm(vec3(p*.9+time*.01,time*.02)),c2=fbm(vec3(p*2.6-time*.02,3.));float az=dot(normalize(v.xz+1e-4),normalize(sun.xz))*.5+.5;
      vec3 dark=vec3(.115,.145,.15),mid=vec3(.33,.38,.37),lit=mix(vec3(.55,.6,.56),vec3(1.,.8,.52),az*az);
      vec3 col=mix(dark,mid,smoothstep(.3,.72,c*.65+c2*.35));float shelf=.17+.10*(1.-az)*-1.+.05*c+.02*c2;
      col=mix(lit*(.8+.25*c2),col,smoothstep(shelf-.05,shelf+.1,y));col=mix(fogc,col,smoothstep(-.01,.07,y));col=mix(col,vec3(.33,.3,.25),dust*.75);
      gl_FragColor=vec4(col,1.);\n#include <colorspace_fragment>\n}` }));
  sky.renderOrder = -1; scene.add(sky);
  const sun = new T.DirectionalLight(0xffdcae, 2.6); sun.castShadow = true; sun.shadow.mapSize.set(2048, 2048); sun.shadow.radius = 5; sun.shadow.bias = -.0004; sun.shadow.normalBias = .03;
  Object.assign(sun.shadow.camera, { left: -9, right: 9, top: 9, bottom: -9, near: 1, far: 80 }); scene.add(sun, sun.target, new T.HemisphereLight(0xb9c6c8, 0x5c5a3c, 1.1));
  // land
  const N = 260, W = 2600, g = new T.PlaneGeometry(W, W, N, N).rotateX(-Math.PI / 2), a = g.attributes.position;
  for (let i = 0; i < a.count; i++) { const s = v => Math.sign(v) * Math.pow(Math.abs(v) / 1300, 1.6) * 1300, x = s(a.getX(i)), z = s(a.getZ(i)); a.setXYZ(i, x, height(x, z), z); } g.computeVertexNormals();
  const land = new T.MeshStandardMaterial({ roughness: .95 });
  land.onBeforeCompile = s => { Object.assign(s.uniforms, U); s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nvarying vec3 wp;').replace('#include <begin_vertex>', '#include <begin_vertex>\nwp=position;');
    s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nvarying vec3 wp;uniform vec4 cut;float wet;' + NOISE).replace('#include <color_fragment>', `
      if(cut.w>.5&&wp.x>cut.x&&wp.x<cut.x+14.&&abs(wp.z-cut.y)<cut.z)discard;
      vec2 r=abs(wp.xz-floor(wp.xz/${ROAD_GAP}.+.5)*${ROAD_GAP}.);bool ns=r.x<r.y;float d=min(r.x,r.y),al=ns?wp.z:wp.x,side=ns?wp.x-floor(wp.x/${ROAD_GAP}.+.5)*${ROAD_GAP}.:0.;
      float n=fbm(wp*.35),f=n3(wp*9.),fine=n3(wp*38.);vec2 id=floor(wp.xz/200.);float k=h3(vec3(id,2.));
      vec3 crop=k<.35?vec3(.20,.25,.07):k<.65?vec3(.42,.34,.14):vec3(.17,.115,.07);float row=sin((h3(vec3(id,5.))>.5?wp.x:wp.z)*5.5);
      crop*=.85+.22*row*smoothstep(160.,20.,length(wp-cameraPosition))+.35*(n-.5);
      vec3 grass=mix(vec3(.12,.17,.05),vec3(.26,.27,.10),n)*(.75+.5*f);vec3 c=mix(grass,crop,smoothstep(16.,19.,d));
      float edge=d+n*.5;c=mix(vec3(.30,.26,.2)*(.7+.5*fine),c,smoothstep(5.2,6.1,edge));wet=0.;
      if(d<4.2){float patchy=fbm(wp*vec3(.5,1.,.12));wet=smoothstep(.45,.65,patchy);c=mix(vec3(.105),vec3(.055),wet)*(.75+.5*fine);
        c*=1.-.25*exp(-pow((abs(abs(d-.0)-1.)*2.2),2.));float w=.75+.5*step(.25,f);
        if(abs(d-3.75)<.07)c=mix(c,vec3(.68),.8*w);if(d<.075&&mod(al,12.)<4.)c=mix(c,vec3(.75,.52,.08),.85*w);}
      diffuseColor.rgb=c;`).replace('#include <roughnessmap_fragment>', 'float roughnessFactor=mix(.95,.32,wet);'); };
  const ground = new T.Mesh(g, land); ground.receiveShadow = true; scene.add(ground);
  // cutaway soil
  const soil = new T.ShaderMaterial({ side: T.DoubleSide, uniforms: { fade: { value: 1 } }, vertexShader: 'varying vec3 p,n;void main(){p=(modelMatrix*vec4(position,1.)).xyz;n=normalize(mat3(modelMatrix)*normal);gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);}',
    fragmentShader: NOISE + `varying vec3 p,n;void main(){float a=fbm(p*vec3(2.,3.5,2.)),b=fbm(p*13.),s=smoothstep(.78,.84,n3(p*9.));vec3 c=mix(vec3(.23,.145,.085),vec3(.40,.27,.165),a)*(.75+.5*b);c=mix(c,vec3(.45,.42,.38),s);
      c=mix(c,vec3(.33,.31,.28)*(.7+.6*b),smoothstep(-.32,-.28,p.y));c=mix(c,vec3(.07)*(.7+.8*b),smoothstep(-.13,-.12,p.y));c*=.6+.4*abs(n.x);c*=1.-.35*smoothstep(-.4,-1.8,p.y);gl_FragColor=vec4(c,1.);\n#include <colorspace_fragment>\n}` });
  const pit = new T.Group(); const pl = (w, h, x, y, z, rx, ry) => { const m = new T.Mesh(new T.PlaneGeometry(w, h), soil); m.position.set(x, y, z); m.rotation.set(rx, ry, 0); pit.add(m); };
  pl(14, 1.8, 0, -.9, 0, 0, Math.PI / 2); pl(14, 1.8, 7, -.9, -7, 0, 0); pl(14, 1.8, 7, -.9, 7, 0, 0); pl(14, 14, 7, -1.8, 0, -Math.PI / 2, 0); pit.visible = false; scene.add(pit);
  // grass
  const blade = new T.BufferGeometry(), v = []; for (let i = 0; i < 7; i++) { const q = i * 2.4, r = .05 + .05 * (i % 3), x = Math.cos(q) * r, z = Math.sin(q) * r, h = .28 + .09 * (i % 4), w = .013; v.push(x - w * Math.sin(q), 0, z + w * Math.cos(q), x + w * Math.sin(q), 0, z - w * Math.cos(q), x * 2.2, h, z * 2.2); }
  blade.setAttribute('position', new T.Float32BufferAttribute(v, 3)); blade.setAttribute('normal', new T.Float32BufferAttribute(v.map((_, i) => i % 3 === 1 ? 1 : 0), 3));
  const gm = new T.MeshStandardMaterial({ side: T.DoubleSide, roughness: .8 }); gm.onBeforeCompile = s => { Object.assign(s.uniforms, U); s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nuniform float time,wind;uniform vec4 cut;').replace('#include <begin_vertex>', `vec3 transformed=position;vec3 o=instanceMatrix[3].xyz;float b=min(1.,wind/110.);transformed.x-=position.y*(b*1.1+(.12+b*.3)*sin(time*(3.+b*9.)+o.x*.6+o.z*.35));transformed.y*=1.-.45*b;if(cut.w>.5&&o.x>cut.x&&o.x<cut.x+14.5&&abs(o.z-cut.y)<cut.z+.3)transformed*=0.;`); };
  const M = 42000, grass = new T.InstancedMesh(blade, gm, M), m4 = new T.Matrix4(), q = new T.Quaternion(), c = new T.Color(); let k = 0;
  for (let i = 0; k < M && i < M * 3; i++) { const u = rnd(i, 1), x = (rnd(i, 2) < .5 ? -1 : 1) * (6.2 + u * u * 46), z = (rnd(i, 3) - .5) * 190; if (roadDist(x, z) < 6) continue; const s = .8 + rnd(i, 4) * 1.3; m4.compose(new T.Vector3(x, height(x, z) - .02, z), q.setFromAxisAngle(new T.Vector3(0, 1, 0), i), new T.Vector3(s, s, s)); grass.setMatrixAt(k, m4); grass.setColorAt(k++, c.setHSL(.17 + rnd(i, 5) * .07, .42, .16 + rnd(i, 6) * .14)); }
  grass.count = k; grass.frustumCulled = false; scene.add(grass);
  // poles, wires, fence, farm
  const wood = new T.MeshStandardMaterial({ color: 0x4a3c2e, roughness: 1 }), poles = [], P = (geo, x, y, z, ry = 0, mat = wood) => { const m = new T.Mesh(geo, mat); m.position.set(x, y + height(x, z), z); m.rotation.y = ry; scene.add(m); return m; };
  const wire = []; for (let i = -12; i < 12; i++) { const z = i * 48 + 20, x = -13; P(new T.CylinderGeometry(.13, .17, 9.5, 8), x, 4.7, z); P(new T.BoxGeometry(2.4, .13, .13), x, 8.8, z); for (const o of [-1.1, 0, 1.1]) for (let s = 0; s < 8; s++) for (const e of [0, 1]) { const t = (s + e) / 8; wire.push(x + o, 8.95 - 4 * .9 * t * (1 - t) + height(x, z + t * 48), z + t * 48); } }
  scene.add(new T.LineSegments(new T.BufferGeometry().setAttribute('position', new T.Float32BufferAttribute(wire, 3)), new T.LineBasicMaterial({ color: 0x15181a })));
  const post = new T.InstancedMesh(new T.CylinderGeometry(.05, .06, 1.3, 6), wood, 200); for (let i = 0; i < 200; i++) { const x = 17, z = (i - 100) * 4; post.setMatrixAt(i, m4.makeTranslation(x, height(x, z) + .6, z)); } scene.add(post);
  const red = new T.MeshStandardMaterial({ color: 0x6d2a22, roughness: .9 }), roof = new T.MeshStandardMaterial({ color: 0x55595a, roughness: .6, metalness: .3 }), white = new T.MeshStandardMaterial({ color: 0xc9c6bb, roughness: .9 });
  const house = (x, z, w, h, l, mat) => { P(new T.BoxGeometry(w, h, l), x, h / 2, z, 0, mat); const s = new T.Shape([new T.Vector2(-w / 2 - .5, 0), new T.Vector2(w / 2 + .5, 0), new T.Vector2(0, h * .6)]); P(new T.ExtrudeGeometry(s, { depth: l + 1, bevelEnabled: false }).translate(0, 0, -l / 2 - .5), x, h, z, 0, roof); };
  house(-120, -170, 13, 7, 20, red); house(-150, -140, 10, 5, 12, white); P(new T.CylinderGeometry(3.2, 3.2, 15, 20), -106, 7.5, -190, 0, roof); house(150, 190, 12, 6, 18, red);
  const leaf = new T.MeshStandardMaterial({ color: 0x2b3820, roughness: 1 }); for (let i = 0; i < 90; i++) { const x = (rnd(i, 11) < .6 ? -1 : 1) * (170 + rnd(i, 12) * 500), z = (rnd(i, 13) - .5) * 1500; if (roadDist(x, z) < 20) continue; const r = 3 + rnd(i, 14) * 3; const t = P(new T.IcosahedronGeometry(r, 2), x, r * 1.1, z, i, leaf), p = t.geometry.attributes.position; for (let j = 0; j < p.count; j++) { const f = .82 + .32 * rnd(Math.round(p.getX(j) * 9), Math.round(p.getY(j) * 9 + p.getZ(j) * 5)); p.setXYZ(j, p.getX(j) * f, p.getY(j) * f, p.getZ(j) * f); } t.geometry.computeVertexNormals(); }
  // tornado: raymarched volume, so it has real depth from every angle
  const TH = 520, TR = 230, tor = new T.Mesh(new T.CylinderGeometry(TR, TR, TH, 32, 1).translate(0, TH / 2, 0), new T.ShaderMaterial({ transparent: true, depthWrite: false, uniforms: { ...U, sun: { value: SUN }, fogc: { value: FOG }, fogk: { value: .0008 }, size: { value: 1 } },
    vertexShader: 'varying vec3 p;varying vec3 e;uniform float size;void main(){p=position;e=(inverse(modelMatrix)*vec4(cameraPosition,1.)).xyz;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}',
    fragmentShader: NOISE + `varying vec3 p,e;uniform float time,size,fogk,dust;uniform vec3 sun,fogc;
      vec2 ctr(float y){float k=y/520.;return vec2(sin(k*3.2+time*.25)*26.*k,cos(k*2.4+time*.2)*20.*k);}
      float den(vec3 q,out float rr){vec2 c=q.xz-ctr(q.y);float r=length(c),k=q.y/520.,R=19.+30.*k+150.*pow(k,2.6);float an=atan(c.y,c.x)+time*(2.6-1.6*k);
        vec3 u=vec3(cos(an)*2.4,q.y*.022-time*.35,sin(an)*2.4);float n=fbm(u+vec3(0,r*.03,0));rr=r/R;float d=smoothstep(1.12,.72,rr+(n-.5)*.75);
        float b=exp(-q.y/20.);float Rb=56.+34.*n;d=max(d,b*smoothstep(1.,.35,r/Rb)*smoothstep(.28,.6,n)*1.1);return d*smoothstep(520.,400.,q.y+n*60.);}
      void main(){vec3 rd=normalize(p-e);float a=dot(rd.xz,rd.xz),b=dot(e.xz,rd.xz),c=dot(e.xz,e.xz)-230.*230.,h=b*b-a*c;if(h<0.)discard;h=sqrt(h);float t0=max((-b-h)/a,0.),t1=(-b+h)/a;
        if(rd.y>0.)t1=min(t1,(520.-e.y)/rd.y);else t1=min(t1,(0.-e.y)/rd.y);float ds=(t1-t0)/44.;if(ds<=0.)discard;float t=t0+ds*h3(vec3(gl_FragCoord.xy,time));float T=1.;vec3 C=vec3(0.);
        for(int i=0;i<44;i++){vec3 q=e+rd*t;float rr,d=den(q,rr);if(d>.01){vec2 nn=normalize(q.xz-ctr(q.y)+1e-3);float l=.5+.5*dot(nn,normalize(sun.xz));vec3 base=mix(vec3(.20,.15,.105),vec3(.125,.15,.155),smoothstep(0.,110.,q.y));
          vec3 col=base*(.45+1.25*l*l)*(1.1-.3*q.y/520.);float s=1.-exp(-d*ds*.13);C+=T*s*col;T*=1.-s;if(T<.02)break;}t+=ds;}
        float al=1.-T;vec3 col=C/max(al,.001);float f=1.-exp(-t0*fogk);col=mix(col,fogc*.8,f*.55);gl_FragColor=vec4(col,al*(1.-dust*.5));\n#include <colorspace_fragment>\n}` }));
  tor.frustumCulled = false; scene.add(tor);
  // wind streaks and flying debris
  const SN = 900, sg = new T.BufferGeometry(), sp = new Float32Array(SN * 6); sg.setAttribute('position', new T.BufferAttribute(sp, 3)); const sm = new T.LineBasicMaterial({ color: 0xcfc6b0, transparent: true, opacity: 0 }), streak = new T.LineSegments(sg, sm); streak.frustumCulled = false; scene.add(streak);
  const DN = 160, deb = new T.InstancedMesh(new T.BoxGeometry(.08, .008, .035), new T.MeshStandardMaterial({ color: 0x5a4a2c, roughness: 1 }), DN); deb.frustumCulled = false; scene.add(deb);
  const wrap = (v, w) => ((v % w) + w) % w - w / 2;
  let run = 0;
  const update = (t, dt, car, windMph, dust) => {
    U.time.value = t; U.wind.value = windMph; U.dust.value = dust; const w = windMph / 2.237; run += w * dt; scene.fog.density = .0011 + dust * .012; scene.fog.color.copy(FOG).lerp(new T.Color(.33, .3, .25), dust); sky.position.copy(car);
    sun.position.copy(car).addScaledVector(SUN, 40); sun.target.position.copy(car); sm.opacity = Math.min(.4, Math.max(0, w - 12) / 130);
    for (let i = 0; i < SN; i++) { const x = car.x + wrap(rnd(i, 21) * 60 - run * (.7 + .5 * rnd(i, 24)), 60), z = car.z + (rnd(i, 22) - .5) * 40, y = height(x, z) + .1 + rnd(i, 23) ** 2 * 7 + .15 * Math.sin(t * 5 + i), L = w * .018 * (.5 + rnd(i, 25)); sp.set([x, y, z, x + L, y + .04, z], i * 6); } sg.attributes.position.needsUpdate = true;
    const amt = Math.max(0, w - 25) / 60; for (let i = 0; i < DN; i++) { const x = car.x + wrap(rnd(i, 31) * 70 - run * (.5 + .4 * rnd(i, 34)), 70), z = car.z + (rnd(i, 32) - .5) * 44, y = height(x, z) + .2 + rnd(i, 33) * 6 + Math.sin(t * 3 + i); const s = i / DN < amt ? .5 + rnd(i, 35) * 1.8 : 0; m4.compose(new T.Vector3(x, y, z), q.setFromEuler(new T.Euler(t * 9 + i, t * 7 + i * 2, i)), new T.Vector3(s, s, s)); deb.setMatrixAt(i, m4); } deb.instanceMatrix.needsUpdate = true;
  };
  const cut = (on, x = 0, z = 0) => { U.cut.value.set(x, z, 7, on ? 1 : 0); pit.visible = on; pit.position.set(x, 0, z); grass.visible = !on || true; };
  return { update, cut, tornado: tor, sky, U };
}
