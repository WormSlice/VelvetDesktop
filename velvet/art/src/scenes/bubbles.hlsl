float3 back(float2 p){
  float t=T*.05;
  float3 c=float3(.03,.05,.14);
  c+=float3(.05,.36,.62)*exp(-length(p-float2(-.55+.2*sin(t),-.2+.15*cos(t*1.3)))*1.9);
  c+=float3(.62,.14,.58)*exp(-length(p-float2(.6+.2*cos(t*.8),.12+.2*sin(t)))*1.8);
  c+=float3(.95,.45,.26)*exp(-length(p-float2(.1+.3*sin(t*.6),.55))*2.6)*.7;
  return c;
}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=(uv-.5)*float2(asp,1);
  float3 c=back(p);
  for(int k=0;k<22;k++){
    float s=k+1,z=k/21.;
    float r=lerp(.02,.14,z*z)*(.7+.6*h1(s+4));
    float sp=lerp(.006,.022,z);
    float y=.5+r-frac(h1(s*1.9)+T*sp)*(1+2*r+.1);
    float x=(h1(s*4.7)-.5)*(asp+.1)+.03*sin(T*.3*(.5+h1(s))+s);
    float2 q=(p-float2(x,y))/r;
    q*=1+.02*sin(atan2(q.y,q.x)*3+T*1.2+s);
    float d=length(q);if(d>1.25)continue;
    float bl=lerp(.10,.015,z);
    float a=ss(1+bl,1-bl,d);
    float3 n=float3(q,sqrt(saturate(1-d*d)));
    // Upside-down, bent view of what is behind.
    float3 in_=back(p-q*r*(1.6-1.1*n.z)*1.6);
    float f=pow(saturate(1-n.z),2.6);
    float3 film=.5+.5*cos(6.283*(float3(0,.33,.67)+f*1.5+.4*q.y+.05*T+s));
    float3 b=in_*(1.05+.35*n.z)+film*f*.62+f*.16;
    b+=pow(saturate(dot(n,normalize(float3(-.5,-.62,.6)))),42)*1.3;
    b+=pow(saturate(dot(n,normalize(float3(.52,.6,.5)))),16)*.25;
    c=lerp(c,b,a*lerp(.45,.95,z));
  }
  c=1-exp(-c*1.5);
  c+=(h2(pos.xy)-.5)/170;
  return float4(c,1);
}
