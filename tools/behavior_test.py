#!/usr/bin/env python3
# Headless behavior test: Xvfb :99 + xdotool clicks/hover, PIL diff asserts.
# Prereq: Xvfb :99 1280x800, pi-cpui running there resized 1280x800, settings open on 常规.
import subprocess,time,os,sys
from PIL import Image,ImageChops
ENV=dict(os.environ,DISPLAY=':99')
def shot(name):
 subprocess.run(['import','-window','root',f'/tmp/bt-{name}.png'],env=ENV,check=True)
 return Image.open(f'/tmp/bt-{name}.png').convert('RGB')
def move(x,y): subprocess.run(['xdotool','mousemove',str(x),str(y)],env=ENV);time.sleep(.9)
def click(x,y): move(x,y);subprocess.run(['xdotool','click','1'],env=ENV);time.sleep(.55)
def diff(a,b,box=None):
 if box: a,b=a.crop(box),b.crop(box)
 d=ImageChops.difference(a,b).convert('L')
 return sum(1 for p in d.getdata() if p>6)
R=[]
def check(name,cond,detail=''): R.append(bool(cond));print(('PASS' if cond else 'FAIL'),name,detail)
base=shot('00')
move(317,90);hov=shot('01');bright=lambda im:max(sum(px)/3 for px in im.crop((285,80,350,100)).getdata());check('tab-hover',bright(hov)>bright(base)+20,f'{bright(base):.0f}->{bright(hov):.0f}')
move(640,400);click(382,241);light=shot('02');check('light-tile',diff(base,light)>200000,diff(base,light))
click(382,291);dark=shot('03');check('dark-tile-back',diff(light,dark)>200000 and diff(base,dark)<6000,f'{diff(light,dark)}/{diff(base,dark)}')
click(695,341);zen=shot('04');check('zenburn-ring',diff(dark,zen,(330,260,770,370))>100,diff(dark,zen,(330,260,770,370)))
click(382,291);click(513,90);ag=shot('05');check('agents-tab',diff(dark,ag)>50000,diff(dark,ag))
click(220,258);gp=shot('06');check('agents-gp',diff(ag,gp,(340,115,1180,736))>3000,diff(ag,gp,(340,115,1180,736)))
click(220,288);plan=shot('07');check('agents-plan',diff(gp,plan,(340,115,1180,736))>3000,diff(gp,plan,(340,115,1180,736)))
move(220,228);sh=shot('08');check('sidebar-hover',diff(plan,sh,(105,213,335,243))>500,diff(plan,sh,(105,213,335,243)))
move(640,400);click(1143,218);off=shot('09');check('switch-off',diff(plan,off,(1120,205,1170,232))>50,diff(plan,off,(1120,205,1170,232)))
click(1143,218);on=shot('10');check('switch-on',diff(off,on,(1120,205,1170,232))>50,diff(off,on,(1120,205,1170,232)))
click(711,90);mcp=shot('11');check('mcp-tab',diff(on,mcp)>30000,diff(on,mcp))
click(220,278);ctx=shot('12');check('mcp-context7',diff(mcp,ctx,(340,115,1180,736))>1000,diff(mcp,ctx,(340,115,1180,736)))
click(220,138);cm=shot('13');check('mcp-codemode',diff(ctx,cm,(340,115,1180,736))>1000,diff(ctx,cm,(340,115,1180,736)))
click(613,90);pl=shot('14');click(220,188);src=shot('15');check('plugins-src',diff(pl,src,(340,115,1180,736))>300,diff(pl,src,(340,115,1180,736)))
click(317,90);mo=shot('16');check('model-tab',diff(src,mo)>30000,diff(src,mo))
click(220,258);mr=shot('17');check('model-row',diff(mo,mr,(105,240,335,275))>500,diff(mo,mr,(105,240,335,275)))
click(1105,193);ps=shot('18');check('provider-switch',diff(mr,ps,(1080,180,1130,210))>50,diff(mr,ps,(1080,180,1130,210)))
click(1105,193);click(219,90);time.sleep(.3)
subprocess.run(['xdotool','mousemove','640','450']+['click','5']*6,env=ENV);time.sleep(.8)
gs=shot('19');check('general-scroll',diff(base,gs)>50000,diff(base,gs))
click(1150,90);closed=shot('20');check('close',diff(gs,closed)>100000,diff(gs,closed))
click(217,776);reopen=shot('21');check('reopen',diff(closed,reopen)>100000,diff(closed,reopen))
subprocess.run(['xdotool','search','--name','Pi','windowfocus','--sync','key','Escape'],env=ENV);time.sleep(.8)
esc=shot('22');check('esc-close',diff(reopen,esc)>100000,diff(reopen,esc))
click(217,776);re2=shot('23');click(40,400);bd=shot('24');check('backdrop-close',diff(re2,bd)>100000,diff(re2,bd))
print('TOTAL',sum(R),'/',len(R));sys.exit(0 if all(R) else 1)
