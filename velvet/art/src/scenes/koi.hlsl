float caus(float2 u){ // net of light on the bottom, tiles every 2*pi
  float2 p=fmod(abs(u),6.28318)-250,q=p;float s=1;
  for(int n=0;n<4;n++){float t=T*.45*(1-3.5/(n+1.));q=p+float2(cos(t-q.x)+sin(t+q.y),sin(t-q.y)+cos(t+q.x));s+=1/length(float2(p.x/(sin(q.x+t)/.005),p.y/(cos(q.y+t)/.005)));}
  s/=4;s=1.17-pow(s,1.4);return saturate(pow(abs(s),8));
}
float2 path(float s,float t){float2 c=float2(frac(s*.618)-.5,frac(s*.382+.21)-.5);return c*float2(1.25,.62)+float2(sin(t*.61+s*2.4)*.34+.13*sin(t*1.7+s*5),cos(t*.47+s*3.1)*.2+.08*cos(t*1.3+s*1.7));}
float4 koi(float2 p,float s,out float sh){
  float t=T*.13*(.7+.5*h1(s))+s*7;
  float2 o=path(s,t),v=normalize(path(s,t+.02)-o);
  float len=.15*(.75+.5*h1(s+3));
  sh=0;
  float2 q0=p-o;if(dot(q0,q0)>.05)return 0;
  float2 q=float2(dot(q0,v),dot(q0,float2(-v.y,v.x)))/len; // x along the body, head at +.5
  float u=.5-q.x;                                       // 0 head .. 1 tail root .. 1.45 fin tips
  float sw=sin(T*2.1*(.8+.4*h1(s))-u*4.6+s*4)*(.015+.075*u*u);
  float y=q.y-sw;
  float w=.115*sqrt(saturate(u*5.5))*(1-ss(.12,1.02,u)*.86);
  float body=ss(.012,-.012,abs(y)-w)*step(u,1.03)*ss(-.005,.03,u);
  float tu=(u-.95)/.5;
  float tw=(.02+.17*tu)*step(0,tu)*ss(1,.86+.2*cos(y*22)*0,tu);
  float cutv=ss(.0,.05,abs(y)-(tu-.62)*.32);
  float tail=ss(.014,-.014,abs(y)-tw)*cutv*step(0,tu)*step(tu,1);
  float2 fp=float2(u-.3,abs(y)-.09);fp=turn(fp,-.75+.18*sin(T*1.7+s));
  float fin=ss(1.05,.9,length(fp/float2(.15,.045)-float2(.9,0)));
  float fp2=ss(1.05,.9,length(turn(float2(u-.66,abs(y)-.06),-.7)/float2(.08,.026)-float2(.9,0)));
  float3 base=float3(.98,.96,.92),mark=h1(s+8)>.62?float3(.95,.62,.16):float3(.91,.25,.12);
  if(h1(s+21)>.8){base=float3(.96,.6,.14);mark=float3(.86,.3,.08);}
  float pt=ns(float2(u*3.4+s*13,y*7+s*3));
  float3 col=lerp(base,mark,ss(.47,.54,pt+.12*(u<.2?1:0)));
  col=lerp(col,float3(.08,.08,.1),ss(.72,.77,ns(float2(u*7+s*31,y*13)))*step(h1(s+5),.5));
  col*=.74+.34*sqrt(saturate(1-pow(y/max(w,.01),2)));
  col*=.94+.08*sin(u*70)*sin(y*110);
  col+=.18*ss(.03,0,abs(y))*ss(.05,.3,u)*ss(.95,.5,u);
  float eye=ss(.02,.012,length(float2(u-.1,abs(y)-.062)));
  col=lerp(col,.05,eye);
  float3 fc=lerp(base,mark,.35)*.9;
  float fa=max(tail,max(fin,fp2))*.62;
  float a=max(body,fa);
  return float4(lerp(fc,col,body),a);
}
float pad(float2 p,float2 c,float r,float a,out float3 col){
  float2 q=turn(p-c,a+.05*sin(T*.3+c.x*9))/r;float d=length(q),an=atan2(q.y,q.x);
  float m=ss(1.01,.97,d+.02*sin(an*7+c.x*20))*ss(.10,.16,abs(an)+.02*(1-d));
  float vein=ss(.05,.0,abs(frac(an*1.9+.5)-.5)/ (1.2+d))*ss(.1,.4,d);
  col=lerp(float3(.13,.34,.14),float3(.3,.52,.2),d*.8+.25*fbm(q*4+c*9,3))+vein*.1;
  col+=float3(.35,.42,.2)*ss(.88,1,d)*.55;col*=.82+.3*saturate(-q.x*.5-q.y*.5+.5);
  return m;
}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=(uv-.5)*float2(asp,1);
  // Slow rings on the surface bend everything below.
  float2 bend=0;float glint=0;
  for(int r=0;r<3;r++){
    float per=7+2*r,ph=frac(T/per+r*.37),id=floor(T/per+r*.37);
    float2 o=(h22(float2(id,r*7+1))-.5)*float2(asp,1);
    float2 v=p-o;float d=length(v),w=ph*.9;
    float amp=exp(-pow((d-w)*17,2))*(1-ph)*.9;
    bend+=v/max(d,.01)*sin((d-w)*85)*amp*.014;glint+=sin((d-w)*85+1.2)*amp;
  }
  float2 b=p+bend+.004*float2(ns(p*9+T*.4)-.5,ns(p*9-T*.4+5)-.5);
  // Bottom: rounded pebbles and moss.
  float2 g=b*17,i=floor(g);float md=9,md2=9;float2 mi=0;
  for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){float2 n=i+float2(x,y);float2 o=n+.15+.7*h22(n);float d=length((g-o)*(.85+.3*h22(n+3)));if(d<md){md2=md;md=d;mi=n;}else md2=min(md2,d);}
  float st=ss(.02,.32,md2-md);float tone=h2(mi+5);
  float3 c=lerp(float3(.015,.05,.045),lerp(float3(.05,.13,.10),float3(.12,.2,.15),tone),st)*(1.12-.5*md);
  c=lerp(c,float3(.03,.13,.07),ss(.4,.75,fbm(b*3.2,4))*.75);
  c+=float3(.16,.3,.2)*caus(b*6+30)*.55;
  c*=1-.25*ss(.2,.9,length(p));
  float3 water=float3(.01,.075,.075);
  for(int k=0;k<8;k++){
    float dep=.55+.45*frac(k*.37+.2),sh;
    float4 s=koi(b+float2(.016,-.026)*dep*1.3,k+1,sh);
    c*=1-.42*s.a*dep;
    float4 f=koi(b,k+1,sh);
    c=lerp(c,lerp(water,f.rgb*.95,.62+.38*dep),f.a);
  }
  c=lerp(c,water,.14);
  // Pads float above: shadow first.
  float4 ps[7]={float4(-.44,-.41,.105,.4),float4(-.36,-.27,.05,2),float4(.43,-.4,.09,3.7),float4(.47,-.2,.055,5),float4(-.45,.4,.075,1.1),float4(.4,.4,.085,4.4),float4(.29,.46,.05,.2)};
  for(int n=0;n<7;n++){
    float2 o=float2(ps[n].x*asp,ps[n].y)+.004*sin(T*.4+n);float3 pc,no;
    c*=1-.42*pad(p+float2(.012,-.02),o,ps[n].z,ps[n].w,no);
    float m=pad(p,o,ps[n].z,ps[n].w,pc);c=lerp(c,pc,m);
    if(n%2==0){ // lotus
      float2 q=(p-o-float2(.012,-.01))/ps[n].z*2.1;float dl=length(q),al=atan2(q.y,q.x)+.3*n;
      for(int l=0;l<3;l++){float R0=1-.27*l;float pe=R0*(.52+.48*pow(abs(cos(al*4+l*.785)),.6));float a=ss(pe,pe-.05,dl);
        c=lerp(c,lerp(float3(1,.93,.95),float3(.95,.5,.66),saturate(dl/R0))*(.86+.07*l),a);}
      c=lerp(c,float3(1,.82,.3),ss(.2,.14,dl));
    }
  }
  float sky=fbm(p*2.2+bend*8+T*.02,4);
  c+=float3(.55,.75,.8)*pow(sky,4)*.22+glint*.05;
  c=saturate(c*1.12);
  c+=(h2(pos.xy)-.5)/220;
  return float4(saturate(c),1);
}
