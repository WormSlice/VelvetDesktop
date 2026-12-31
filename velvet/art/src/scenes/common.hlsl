cbuffer C:register(b0){float2 R;float T;float asp;float2 M;float bass;float beat;float4 c0;float4 c1;float4 c2;};
Texture2D tex:register(t0);SamplerState S:register(s0);
float h1(float n){return frac(sin(n*127.1)*43758.5453);}
float h2(float2 p){p=frac(p*float2(123.34,456.21));p+=dot(p,p+45.32);return frac(p.x*p.y);}
float2 h22(float2 p){float n=h2(p);return float2(n,h2(p+n+17.1));}
float ns(float2 p){float2 i=floor(p),f=frac(p);f=f*f*f*(f*(f*6-15)+10);return lerp(lerp(h2(i),h2(i+float2(1,0)),f.x),lerp(h2(i+float2(0,1)),h2(i+1),f.x),f.y);}
float ns1(float x){float i=floor(x),f=frac(x);f=f*f*(3-2*f);return lerp(h1(i),h1(i+1),f);}
static const float2x2 rot=float2x2(.8,.6,-.6,.8);
float fbm(float2 p,int o){float a=.5,s=0;for(int i=0;i<o;i++){s+=a*ns(p);p=mul(rot,p)*2.03+13.7;a*=.5;}return s;}
float fbm1(float x,int o){float a=.5,s=0;for(int i=0;i<o;i++){s+=a*ns1(x);x=x*2.07+7.3;a*=.5;}return s;}
float ss(float a,float b,float x){return smoothstep(a,b,x);}
float seg(float2 p,float2 a,float2 b){float2 pa=p-a,ba=b-a;return length(pa-ba*saturate(dot(pa,ba)/dot(ba,ba)));}
float2 turn(float2 p,float a){float s,c;sincos(a,s,c);return float2(c*p.x+s*p.y,c*p.y-s*p.x);}
#define PX (1.5/R.y)
