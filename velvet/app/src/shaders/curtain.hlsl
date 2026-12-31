// A velvet curtain of two halves that opens from the middle, lit by one lamp. Premultiplied: where it is open there is
// only its shadow.
cbuffer C:register(b0){float2 R;float T;float open;float2 L;float lit;float hit;float3 tint;float motes;};
float h2(float2 p){p=frac(p*float2(123.34,456.21));p+=dot(p,p+45.32);return frac(p.x*p.y);}
float ns(float2 p){float2 i=floor(p),f=frac(p);f=f*f*(3-2*f);return lerp(lerp(h2(i),h2(i+float2(1,0)),f.x),lerp(h2(i+float2(0,1)),h2(i+1),f.x),f.y);}

// How far the first knock has gone through the cloth.
float wave(float2 p){
  if(hit<=0)return 0;
  float r=length(p-float2(.5*R.x/R.y,.40)),d=r-hit*.95;
  return sin(d*42)*exp(-abs(d)*8)*exp(-hit*1.5);
}
// Height of the cloth at a distance from its free edge. Folds are wide, uneven and lean a little as they fall.
float cloth(float m,float y,float seed){
  // At the free edge both halves are in a valley, so they meet without a step.
  float loose=smoothstep(0,.35,m);
  float w=m*6.4+loose*(.75*(ns(float2(m*2.6+seed,y*.5))-.5)+.07*sin(y*2.1+m*3+T*.45)+.04*sin(T*.8+m*9));
  float i=floor(w),f=frac(w);
  float big=pow(saturate(.5-.5*cos(f*6.2832)),.70)*(.70+.30*h2(float2(i,floor(seed))));
  float w2=w*3+1.2*loose*ns(float2(m*3+seed*2,y*.9));
  float small=.5-.5*cos(w2*6.2832);
  return big*.88+small*.12*loose;
}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float asp=R.x/R.y,x=uv.x*asp,y=uv.y,mid=asp*.5;
  // The top is pulled; the bottom comes after it.
  float o=saturate(open*1.30-(1-pow(1-y,1.6))*.30);
  o=o*o*(3-2*o);
  bool left=x<mid;
  float u=left?x:asp-x,edge=mid*(1-o)+.004*sin(y*5+T*.7)*step(.001,open),d=edge-u,seed=left?3.7:11.2;
  float squeeze=lerp(1,.34,o),m=d/squeeze,e=.0022;
  float2 p=float2(x,y);
  float side=left?-1:1;
  float h=cloth(m,y,seed)+.5*wave(p);
  float hx=(cloth(m+e/squeeze,y,seed)-cloth(m-e/squeeze,y,seed))/(2*e)*side+.5*(wave(p+float2(e,0))-wave(p-float2(e,0)))/(2*e);
  float hy=(cloth(m,y+e,seed)-cloth(m,y-e,seed))/(2*e)+.5*(wave(p+float2(0,e))-wave(p-float2(0,e)))/(2*e);
  // The free edge is rolled.
  float roll=smoothstep(0,.020,d);h*=lerp(.55,1,roll);
  float A=.042;
  float3 n=normalize(float3(-hx*A,-hy*A,1));
  float3 lp=float3(L.x*asp,L.y,.62),q=float3(x,y,h*A);
  float3 l=normalize(lp-q);
  float dist=length((lp.xy-q.xy)*float2(.92,1));
  float pool=exp(-dist*dist*1.35)+.16*exp(-dist*.9);
  float dif=saturate(dot(n,l)),graze=pow(1-saturate(n.z),1.15);
  // Velvet shines at its sides, not at the front.
  float3 sheen=lerp(tint*2.6+.05,float3(1,.72,.66),.42);
  float nap=.86+.28*ns(float2(m*46+seed*9,y*7))+.10*(h2(floor(pos.xy))-.5);
  float3 col=tint*(.10+1.25*dif*dif)+sheen*graze*saturate(.10+dot(n,l))*1.75;
  col*=lerp(.10,1,smoothstep(.0,.55,h))*nap*pool*lit;
  if(hit>0){
    float r=length(p-float2(mid,.40));
    col+=float3(1,.80,.62)*(exp(-abs(r-hit*1.25)*34)*exp(-hit*2.6)*.75+exp(-r*5.5)*exp(-hit*4.2)*1.1);
  }
  float a=saturate(d*R.y+.5);
  float4 outc=float4(col*a,a);
  // Its shadow over what is behind.
  float s=.72*exp(-max(-d,0)/.075)*(1-a)*saturate((1-o)*6);
  outc.a+=s;
  // Dust in the light.
  float3 dust=0;
  [unroll]for(int i=0;i<3;i++){
    float k=5+i*4;float2 g=p*k+float2(T*(.11+.05*i),-T*(.16+.06*i))+i*17.3;
    float2 c=floor(g),f=frac(g)-.5;float r=h2(c+i*3.1);
    if(r>.62){float2 at=(float2(h2(c+5.2),h2(c+9.4))-.5)*.8;at+=.12*float2(sin(T*.9+r*40),cos(T*.7+r*31));
      float z=length(f-at)/k;dust+=float3(1,.86,.70)*exp(-z*z*(150000.0*(1+2.2*h2(c+2.7))*(1+i)))*(.35+.65*sin(T*(1+r)+r*50)*sin(T*(1+r)+r*50));}
  }
  outc.rgb+=dust*pool*lit*motes*.55;
  return saturate(outc);
}
