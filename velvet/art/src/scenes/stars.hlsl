float2 star(float2 i,float s){float2 h=h22(i+s);return i+.5+.38*sin(T*(.16+.22*h.yx)+h*6.283);}
float3 net(float2 p,float s,float w){
  float2 i=floor(p);float3 c=0;float2 n[9];int k=0;
  for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++)n[k++]=star(i+float2(x,y),s);
  for(int j=0;j<9;j++){
    float2 d=p-n[j];float b=h2(floor(n[j])+s);
    float tw=.65+.35*sin(T*(.7+b)+b*30);
    c+=lerp(float3(.6,.78,1),float3(1,.82,.7),b*b)*(.0011*tw/(dot(d,d)+.0004)+exp(-dot(d,d)*260)*.4)*w;
    if(j!=4){float l=length(n[j]-n[4]);c+=float3(.36,.55,1)*ss(.022,.0,seg(p,n[4],n[j]))*ss(1.25,.55,l)*.42*w;}
  }
  c+=float3(.36,.55,1)*w*.42*(ss(.022,0,seg(p,n[1],n[3]))*ss(1.25,.55,length(n[1]-n[3]))+ss(.022,0,seg(p,n[1],n[5]))*ss(1.25,.55,length(n[1]-n[5]))
    +ss(.022,0,seg(p,n[7],n[3]))*ss(1.25,.55,length(n[7]-n[3]))+ss(.022,0,seg(p,n[7],n[5]))*ss(1.25,.55,length(n[7]-n[5])));
  return c;
}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=(uv-.5)*float2(asp,1);
  float2 par=(M-.5)*.05;
  float n=fbm(p*1.6+T*.008,5),n2=fbm(p*2.3-T*.006+7,5);
  float3 c=lerp(float3(.012,.016,.05),float3(.05,.07,.2),n);
  c+=float3(.3,.09,.36)*pow(n2,3)*1.15+float3(.02,.24,.4)*pow(n,3.4)*1.3;
  float2 g=p*130,i=floor(g);float b=h2(i);
  c+=step(.955,b)*exp(-dot(frac(g)-.5,frac(g)-.5)*26)*(.3+.6*h2(i+3));
  c+=net(turn(p+par*.5,T*.004)*7+3,11,.4);
  c+=net(turn(p+par,-T*.003)*4.1,3,1);
  c=1-exp(-c*1.4);
  c+=(h2(pos.xy)-.5)/170;
  return float4(c,1);
}
