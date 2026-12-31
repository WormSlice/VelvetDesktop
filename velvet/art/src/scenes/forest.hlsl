// Pines of one row: each cell holds one tree with ragged branches.
float pines(float2 p,float n,float hmin,float hmax,float seed){
  float a=0;float x=p.x*n+seed*17;
  for(int k=-1;k<=1;k++){
    float i=floor(x)+k,r=h1(i+seed*31),r2=h1(i*1.7+seed*11);
    float cx=i+.5+(r-.5)*.8,h=lerp(hmin,hmax,r2*r2*.6+r*.4);
    float t=p.y/h;if(t<0||t>1)continue;
    float br=frac(t*(9+r*5)+.12*sin(x*9)),w=(1-t)*(.62+.2*r)*(.55+.45*(1-br))+.03;
    w*=1+.25*(ns(float2(x*14,p.y*140))-.5);
    a=max(a,ss(w,w-.09,abs(x-cx+.02*sin(T*.5+i)*t)));
  }
  return a;
}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=float2(uv.x*asp,1-uv.y);
  float2 sun=float2(asp*.7,.76);float d=length(p-sun);
  float3 c=lerp(float3(.77,.83,.83),float3(.45,.56,.62),ss(.3,1.1,p.y));
  c+=float3(1,.95,.8)*(exp(-d*2.6)*.32+exp(-d*11)*.5);
  float3 mist=float3(.72,.79,.79)+float3(.2,.16,.08)*exp(-d*1.8);
  for(int k=0;k<5;k++){
    float f=k/4.;
    float base=lerp(.44,.02,f)+.035*fbm1(p.x*(1.4+f)+k*5.3,3);
    float2 q=float2(p.x+T*.0012*(k+1),p.y-base);
    float a=q.y<0?1:pines(q,lerp(26,5.5,f*f),lerp(.05,.2,f),lerp(.12,.5,f),k+1);
    float3 tree=lerp(float3(.56,.66,.67),float3(.035,.075,.075),pow(f,.62));
    tree+=float3(.25,.2,.1)*exp(-d*2.4)*(1-f)*.6;
    c=lerp(c,tree,a);
    // Fog pooled at the feet of every row, drifting.
    float fog=fbm(float2(p.x*1.7-T*.02*(1+f),p.y*4+k*3+T*.008),4);
    float low=ss(base+.24,base-.03,p.y);
    c=lerp(c,mist*(1-.34*f),saturate(low*(.25+1.1*fog)*(.95-.45*f)));
  }
  // Light between the trunks.
  float an=atan2(p.y-sun.y,p.x-sun.x);
  c+=float3(1,.92,.7)*pow(ns1(an*13+T*.03)*ns1(an*29-T*.02),2)*exp(-d*1.5)*.32*ss(.02,.3,d);
  for(int j=0;j<16;j++){
    float s=j+1;
    float2 o=float2(frac(h1(s)+.02*sin(T*.21+s*3)+T*.002)*asp,.05+.3*h1(s+40)+.03*sin(T*.4+s*5));
    float g=pow(.5+.5*sin(T*(.5+h1(s+9))+s*7),3);
    float e=length(p-o);
    c+=float3(1,.86,.42)*g*(exp(-e*e*42000)+.16*exp(-e*70));
  }
  c*=1-.28*pow(length(uv-.5)*1.25,2.4);
  c+=(h2(pos.xy)-.5)/220;
  return float4(saturate(c),1);
}
