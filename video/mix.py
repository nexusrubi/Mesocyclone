# python3 mix.py film.json SOUND_DIR out.wav   builds the soundtrack from real recordings, timed by the physics
import json,sys,wave,numpy as np
film,src,out=sys.argv[1:];F=json.load(open(film));SR=48000;fps=F['FPS'];tr=F['track'];N=int(len(tr)/fps*SR)+SR;mix=np.zeros((N,2));rng=np.random.default_rng(4)
def load(n,a=0,b=None):
    w=wave.open(f'{src}/{n}.wav');x=np.frombuffer(w.readframes(w.getnframes()),np.int16).reshape(-1,2)/32768.;x=x[int(a*SR):int(b*SR) if b else None];return x/np.sqrt((x**2).mean())*.1
def loop(x,c=.4):
    k=int(c*SR);r=np.linspace(0,1,k)[:,None];y=x[:-k].copy();y[:k]=y[:k]*np.sqrt(r)+x[-k:]*np.sqrt(1-r);return y
def curve(f): return np.interp(np.arange(N)/SR*fps,np.arange(len(tr)),[f(x) for x in tr],right=0)
def smooth(c,s=.08): k=int(s*SR);p=np.cumsum(np.pad(c,(k,0),mode='edge'));return (p[k:]-p[:-k])/k
def bed(x,g,rate=None):
    L=loop(x);ph=np.cumsum(rate) if rate is not None else np.arange(N,dtype=float);ph%=len(L)-1;i=ph.astype(int);f=(ph-i)[:,None];mix[:]+=(L[i]*(1-f)+L[i+1]*f)*g[:,None]
def hit(x,t,g=1,rate=1,fin=.01,fout=.15,pan=0,lp=0):
    n=int(len(x)/rate);p=np.arange(n)*rate;y=np.stack([np.interp(p,np.arange(len(x)),x[:,c]) for c in(0,1)],1)
    if lp: S=np.fft.rfft(y,axis=0);S*=(1/(1+(np.fft.rfftfreq(n,1/SR)/lp)**4))[:,None];y=np.fft.irfft(S,n,axis=0)
    e=np.minimum(1,np.minimum(np.arange(n)/(fin*SR),(n-np.arange(n))/(fout*SR)));y*=e[:,None]*g;y*=[1-max(0,pan),1+min(0,pan)];a=int(t*SR);m=min(n,N-a);mix[a:a+m]+=y[:m] if m>0 else 0
shots=F['shots'];dist=[0]*len(tr)
for s in range(len(shots)):
    ix=[i for i,x in enumerate(tr) if x['shot']==s];leave=shots[s][0]=='meso';d=0
    stop=[i for i in ix if tr[i]['speed']<.3];z=stop[0] if stop else ix[0]
    for i in range(z,ix[0]-1,-1): d+=tr[i]['speed']/fps;dist[i]=d
    d=0
    if leave:
        for i in range(z,ix[-1]+1): d+=tr[i]['speed']/fps;dist[i]=d
for i,x in enumerate(tr): x['near']=1/(1+dist[i]/7);x['cut']=min(1,(i-min(j for j in range(max(0,i-3),i+1) if tr[j]['shot']==x['shot']))/2+.35)
rate=smooth(curve(lambda x:.92+(x['rpm']-800)/1900));diesel=('d3','tiv2')
bed(load('cummins',12,58),smooth(curve(lambda x:(x['id'] in diesel)*x['near']*(.75+.8*x['gas']+.3*min(1,x['speed']/12))*(.55 if x['parked'] else 1))),rate)
bed(load('v8idle',9.5,16),smooth(curve(lambda x:(x['id'] not in diesel)*x['near']*(.7+1.1*x['gas']+.35*min(1,x['speed']/12)))),rate)
road=load('tahoe',2.6,5.2);bed(road,smooth(curve(lambda x:x['near']*min(1,x['speed']/16)*.8)))
bed(load('highwind',11,25),smooth(curve(lambda x:.16+min(1,x['wind']/140)*.75),.3))
bed(load('windblow',2,12),smooth(curve(lambda x:np.clip((x['wind']-50)/130,0,1)*1.4),.3))
bed(load('tornado',1,28),smooth(curve(lambda x:np.clip((x['wind']-70)/120,0,1)**1.3*2.1),.3),np.interp(np.arange(N)/SR*fps,np.arange(len(tr)),[.72+x['wind']/900 for x in tr]))
bed(load('scrape',40.4,45.4),smooth(curve(lambda x:min(1,x['speed']/2)*1.5 if x['state']=='Sliding' else 0),.1))
hit(load('tahoe',.6,6.8),0,1.5,fout=1.2)                                   # a real Chevy Tahoe for Dominator 1
slam=load('slam',0,3);hoist=load('hoist',7.5,17);fork=load('forklift',5,13.5);air=load('airrel',0,4.5);sledge=[load('spike',a,a+.95) for a in(3.3,4.7,6.7,8.4,10.1,12.5)]
E={(e['id'],e['k']):e['t'] for e in F['events']}
def clip(x,d): return x[:int(d*SR)]
for id in('d1','d2','d3','tiv2'):
    a,b=E[id,'lower_start'],E[id,'lower_end']
    if id in('d1','d2'): hit(clip(hoist,b-a+.1),a,1.5,.95,.12,.25);hit(clip(fork,b-a),a,.4,.8,.2,.3)
    else: hit(air,a,1.7,.85,.005,.8);hit(clip(hoist,b-a),a,.5,.8,.2,.3)
    hit(slam,a+(b-a)*(.72 if id!='tiv2' else .95),1.15 if id=='d1' else .9,.62,.002,.8,lp=900)
    if (id,'skirt_start') in E: a,b=E[id,'skirt_start'],E[id,'skirt_end'];hit(clip(fork,b-a+.1),a,1.25,1.05,.08,.15);hit(slam,b-.12,1.4,.85,.002,.8);hit(sledge[1],b-.1,.35,.6)
    if (id,'spikes_start') in E:
        a,b=E[id,'spikes_start'],E[id,'spikes_end'];hit(clip(fork,(b-a)*1.3),a,1.1,1.3,.06,.12)
        for j in range(4): hit(sledge[j],a+(b-a)*.55+j*.035,.75,.62+.05*j,.001,.3,pan=(-.5,.5)[j%2])
        hit(slam,a+(b-a)*.55,1,.75,.002,.8);hit(load('debris',0,2),a+(b-a)*.55,.5);hit(slam,b-.05,.8,1.1,.002,.5);hit(air,b+.05,.45,1.3,.005,.9)
hit(load('brakes',5.0,6.6),shots[3][1]+2.6,.7)
th=load('thunder',.8,12);hit(th,shots[1][1]-1.2,.55,.85,.05,4,lp=1500);hit(th,shots[4][1]+.5,.4,.75,.05,4,lp=900);hit(load('thunder',7,16),shots[5][1]+2.2,1.0,.8,.02,4)
for i,x in enumerate(tr):                                                   # debris hitting the armor
    if x['wind']>110 and rng.random()<(x['wind']-100)/900: hit(sledge[rng.integers(6)],i/fps,.06+.16*rng.random(),.7+rng.random()*1.1,.001,.3,pan=rng.uniform(-.7,.7))
edge=np.ones(N)
for _,a,d in shots:                                                         # dip at each cut, matching the picture
    t=np.arange(N)/SR;edge*=1-.75*np.clip(1-np.abs(t-a)/.3,0,1)*(a>0)
T=len(tr)/fps;t=np.arange(N)/SR;edge*=np.clip((T-t)/1.2,0,1)*np.clip(t/.3,0,1);mix*=edge[:,None];mix=np.tanh(mix*1.5)*.85;y=(mix[:int(T*SR)]*32767).astype(np.int16)
w=wave.open(out,'wb');w.setnchannels(2);w.setsampwidth(2);w.setframerate(SR);w.writeframes(y.tobytes());w.close()
print('per second dB',' '.join(str(int(20*np.log10(np.sqrt((mix[i*SR:(i+1)*SR]**2).mean())+1e-6))) for i in range(int(T))),'peak',np.abs(mix).max())
