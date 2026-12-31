// Big summer cumulus: soft balls heaped on a flat base, eaten away by noise.
float2 cloud(float2 p,float2 c,float s,float seed){
  p=(p-c)/s;float d=9;
  for(int i=0;i<9;i++){
    float f=i/8.,r=h1(seed+i*3.7);
    float2 o=float2((f-.5)*2.1,(1-pow(abs(f*2-1),1.7))*(.25+.62*r));
    d=min(d,length((p-o)*float2(1,1.05))-(.3+.2*h1(seed+i*7.1)));
  }
  float n=fbm(p*3.1+seed+T*.012,4);
  d+=(.5-n)*.42;
  float a=ss(.05,-.05,d)*ss(-.24,-.05,p.y+n*.16-.05);
  float l=saturate(.5+.62*p.y+(n-.5)*1.3-.35*saturate(-d));
  return float2(a,l);
}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=float2(uv.x*asp,1-uv.y);float hz=.3;
  float3 c=lerp(float3(.68,.89,1.),float3(.13,.45,.93),ss(hz,.95,p.y));
  float2 sun=float2(asp*.8,.9);float sd=length(p-sun);
  c+=float3(1,.95,.75)*(exp(-sd*3.5)*.35+exp(-sd*16)*.8);
  float ci=fbm(float2(p.x*1.2-T*.006,p.y*7+p.x*.8),5);
  c=lerp(c,1,ss(.52,.9,ci)*.42*ss(.5,.9,p.y));
  float4 cl[4]={float4(asp*.36,.41,.27,3),float4(asp*.93,.38,.17,11),float4(asp*.04,.55,.12,23),float4(asp*.64,.68,.1,37)};
  for(int i=3;i>=0;i--){
    float w=asp+1.2;
    float x=frac((cl[i].x+.6+T*.0022*(2+i))/w)*w-.6;
    float2 k=cloud(p,float2(x,cl[i].y),cl[i].z,cl[i].w);
    float3 s=lerp(float3(.57,.74,.94),float3(1,1,.99),ss(.12,.8,k.y));
    c=lerp(c,s,k.x);
  }
  // Sea.
  if(p.y<hz){
    float d=(hz-p.y)/hz,z=1/(d+.04);
    float n=ns(float2(p.x*z*2.4+T*.15,z*6-T*.7))+.5*ns(float2(p.x*z*6,z*14+T));
    float3 s=lerp(float3(.33,.71,.92),float3(.06,.33,.68),ss(0,.55,d));
    s+=.12*ss(.85,1.25,n);
    float gl=exp(-pow((p.x-sun.x)/(.12+d*.5),2))*ss(.95,1.3,n+.15);
    s+=gl*.75;
    c=lerp(s,c,ss(hz-.004,hz,p.y)*.6);
  }
  // Power line crossing the view.
  float px=asp*.86;float ink=0;
  float2 q=float2(p.x-px,p.y);
  ink=max(ink,ss(PX,-PX,abs(q.x)-.0052)*step(q.y,.86));
  ink=max(ink,ss(PX,-PX,max(abs(q.x)-.066,abs(q.y-.815)-.0045)));
  ink=max(ink,ss(PX,-PX,max(abs(q.x)-.05,abs(q.y-.755)-.004)));
  for(int j=0;j<5;j++){
    float2 at=j<3?float2((j-1)*.058,.826):float2((j-3.5)*.08,.765);
    ink=max(ink,ss(.0055,.0035,length((q-at)*float2(1,.7))));
    float sag=.1+.012*j+.003*sin(T*.7+j);
    float t=q.x-at.x;float yl=at.y-sag*(1-pow(t/.95+ (t<0?1:-1),2));
    yl=t<0?at.y-sag*(1-pow((t+.95)/.95,2))*step(-1.9,t):at.y-sag*(1-pow((t-.95)/.95,2));
    ink=max(ink,ss(PX*1.4,0,abs(q.y-yl)-.0004)*.8);
  }
  c=lerp(c,float3(.1,.15,.24),ink);
  // Grass on the hill, bending in gusts.
  for(int g=0;g<3;g++){
    float f=g/2.;
    float hill=.2-.075*g+.075*sin(p.x*1.6+g*1.7+2.2)+.02*sin(p.x*4.1+g);
    float gust=fbm1(p.x*1.3-T*.5,2)-.35;
    float sx=p.x+(p.y-hill)*gust*1.3;
    float bl=0;for(int b=0;b<2;b++){float i=floor(sx*(150-30*g)+b*.5);bl=max(bl,h1(i+g*91+b*7)*ss(.5,.05,abs(frac(sx*(150-30*g)+b*.5)-.5)));}
    float top=hill+(.012+.026*f)*bl;
    float a=ss(-PX,PX,top-p.y);
    float3 gr=lerp(float3(.2,.58,.2),float3(.07,.35,.17),f)*(.8+.5*bl*ss(hill-.05,hill+.03,p.y));
    gr=lerp(gr,float3(.72,.88,.36),.35*ss(.02,.0,abs(p.y-top))*bl)+.09*gust*(1-f);
    gr*=.72+.4*fbm(float2(p.x*7,p.y*13),3);
    c=lerp(c,gr,a);
  }
  c+=(h2(pos.xy)-.5)/240;
  return float4(saturate(c),1);
}
