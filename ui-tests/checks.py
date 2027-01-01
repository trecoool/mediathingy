# What the test files share: the count of the checks, reading and pressing what is on screen.
import asyncio,json,sys
n=[0,0]; J=json.dumps
def ok(name,c,info=""): n[0 if c else 1]+=1; print("ok  " if c else "FAIL",name,str(info)[:260],flush=True)
FIT="return [document.documentElement.scrollWidth-innerWidth,[...document.querySelectorAll('a,button,select,input:not([type=checkbox]):not([type=radio]),summary,.option')].filter(e=>e.offsetWidth&&(e.offsetHeight<44||e.offsetWidth<44)).map(e=>e.outerHTML.slice(0,90)).slice(0,3)]"
SIZES=((360,640),(390,844),(768,1024),(1366,768))
PANEL="[role=tabpanel]:not([hidden])"
SETUP="return await (await import('/backend.js')).backend.setup()"
async def text(f,s="body"): return await f.js(f"return document.querySelector({J(s)})?.innerText??''")
async def until(f,cond,t=20):
    for _ in range(int(t/.2)):
        if await f.js("return !!("+cond+")"): return True
        await asyncio.sleep(.2)
    return False
async def press(f,label,root="body"): # real click on a visible button by its text
    await f.js(f"document.getElementById('hit')?.removeAttribute('id');const b=[...document.querySelector({J(root)}).querySelectorAll('button,a,label')].find(b=>b.offsetWidth&&b.innerText.trim().startsWith({J(label)}));b.scrollIntoView({{block:'center'}});b.id='hit'")
    await f.click("#hit")
async def sort(f,by,wait=.5): await f.js(f"const b=document.querySelector('#sort [value={by}]');if(!b.ariaCurrent)b.click()"); await asyncio.sleep(wait) # as from the keyboard: the menu may be out of sight
def finger(id,x,y,to,ms=120,kind="touch",end=0): # down, a straight move, held for a while if asked, up
    steps=[dict(type="pointerMove",x=round(x+(to[0]-x)*k/4),y=round(y+(to[1]-y)*k/4),duration=ms//4) for k in(1,2,3,4)]
    return dict(type="pointer",id=id,parameters=dict(pointerType=kind),actions=[dict(type="pointerMove",x=x,y=y),dict(type="pointerDown",button=0),*steps,*([dict(type="pause",duration=end)] if end else []),dict(type="pointerUp",button=0)])
async def move(f,*fingers,wait=.7): await f.cmd("input.performActions",context=f.ctx,actions=list(fingers)); await asyncio.sleep(wait)
async def pull(f,down=120,x=200,y=300,across=0,wait=.1,**k): await move(f,finger("p",x,y,(x+across,y+down),**k),wait=wait)
BAR="(s=>s.visibility==='visible'&&s.opacity>.9)(getComputedStyle(document.getElementById('fetching')))"
async def tab(f,at): await f.js("scrollTo(0,0)"); await f.click(f"[role=tab]:nth-child({at+1})")
async def fit(f,name,sizes=SIZES):
    for w,h in sizes: await f.size(w,h,2); await asyncio.sleep(.2); r=await f.js(FIT); ok(f"{name} fit {w}",r[0]<=0 and not r[1],r)
async def title(f,q,lib,test):
    await f.go(f"index.html?sample={q}#/{lib}"); await asyncio.sleep(.6)
    id=await f.js(f"const {{backend}}=await import('/backend.js');const s=await backend.states();for(const r of await backend.library('{lib}')){{const d=await backend.item(r.id);const main=d.groups.filter(g=>!g.extra),videos=main.flatMap(g=>g.videos),mark=s.titles[r.id];if({test})return r.id}}")
    assert id,test
    await f.js(f"location.hash='#/{lib}/'+encodeURIComponent({J(id)})"); await asyncio.sleep(.7); return id
def run(main):
    asyncio.run(main()); print("passed",n[0],"failed",n[1]); sys.exit(1 if n[1] else 0)
