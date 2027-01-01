# Swipe on the list: next library, the one before, and every touch that must not change it. Pull from its top: check for changes.
import asyncio
from browser import FF
from checks import *
STATE="return [location.hash,document.getElementById('name').textContent,scrollY,document.getElementById('libraries').open]"
SLIDES="window.slides=[];document.addEventListener('animationstart',e=>{if(e.animationName==='slide')slides.push([getComputedStyle(e.target).getPropertyValue('--from').trim(),e.target.id])})"
async def swipe(f,x,to,y=500,down=0,**k): await move(f,finger(k.get("kind","a"),x,y,(to,y+down),**k))
async def main():
  async with FF() as f:
    await f.size(390,844,2); await f.go("index.html?sample=x#/films"); await f.js(SLIDES); steps=await f.js("return history.length")
    async def at(name,hash,slides=None):
        r=await f.js(STATE); s=await f.js("return slides.splice(0)"); ok(name,r[0]==hash and (slides is None or s==slides),(r,s))
    left=lambda **k: swipe(f,300,120,**k); right=lambda **k: swipe(f,120,300,**k)
    # both ways, both ends
    await right(); await at("first library: nothing before","#/films",[])
    await left(); await at("left: the next one, from the right","#/series",[["48px","titles"]])
    await left(); await at("left again, empty library","#/shorts"); await left(); await at("last library: nothing after","#/shorts",[]); await right(kind="mouse"); await at("mouse: same library","#/shorts",[])
    await right(); await at("right from an empty library","#/series",[["-48px","titles"]]); await right(); await at("right: the first","#/films",[["-48px","titles"]])
    ok("nothing added to the back button",await f.js("return history.length")==steps)
    # what is not a swipe
    for name,do in(("vertical",swipe(f,200,200,y=600,down=-300)),("slanted",swipe(f,300,200,down=70)),("short",swipe(f,300,250)),("slow",left(ms=800)),("held",left(end=600)),
      ("from the right edge",swipe(f,380,150)),("from the left edge",swipe(f,10,250)),("on the header",left(y=80)),
      ("two fingers",move(f,finger("a",300,400,(120,400)),finger("b",320,600,(140,600)))),("second finger on the header",move(f,finger("a",300,400,(120,400)),finger("b",320,80,(320,80))))):
      await do; await at(name+": same library","#/films",[])
    # place and search as with the button
    await f.js("scrollTo(0,9000)"); await asyncio.sleep(.4); y=await f.js("return scrollY"); await left(); r=await f.js(STATE); await right(); r+=await f.js(STATE); ok("each library at its place",r[0]=="#/series" and r[2]==0 and r[4]=="#/films" and abs(r[6]-y)<2,(r,y))
    await f.js("const s=document.getElementById('search');s.value='ta';s.dispatchEvent(new Event('input'))"); await left(); r=await f.js("return [location.hash,document.getElementById('search').value,document.getElementById('count').textContent]"); ok("search kept",r[:2]==["#/series","ta"] and " of 64" in r[2],r); await right(); await f.js("document.getElementById('clear').click()")
    # the order of the settings
    await f.js("localStorage.setItem('libraries','[\"series\",\"shorts\",\"films\"]')"); await f.go("blank.html"); await f.go("index.html?sample=x#/films"); await f.js(SLIDES); await left(); await at("order of the settings: films is last","#/films"); await right(); await at("before it: shorts","#/shorts"); await f.js("localStorage.clear()")
    # menus, posters
    await f.go("blank.html"); await f.go("index.html?sample=x#/films"); await f.js(SLIDES)
    for menu in("libraries","sort"): await f.js(f"document.getElementById('{menu}').open=true"); await asyncio.sleep(.3); await left(); await at(menu+" open: same library","#/films",[]); await f.js(f"document.getElementById('{menu}').open=false"); await asyncio.sleep(.3)
    await f.js("scrollTo(0,0)"); await asyncio.sleep(.3)
    x,y=await f.js("const r=document.querySelectorAll('.card a')[2].getBoundingClientRect();return [Math.round(r.x+r.width/2),Math.round(r.y+60)]"); await f.js("window.clicks=0;addEventListener('click',()=>clicks++,true)")
    await swipe(f,x,x-80,y=y); r=await f.js("return clicks"); await at("swipe within a poster: library changed, no title","#/series"); ok("and no click",r==0,r); await right()
    await f.tap(x,y); r=await f.js("return location.hash"); ok("tap: the title opens",r.startswith("#/films/"),r); await left(); ok("title page: no swipe",await f.js("return location.hash")==r)
    # pulled down from the top
    await f.go("blank.html"); await f.go("index.html?sample=x#/films"); await f.js("const {backend:b}=await import('/backend.js');const r=b.refresh;window.asked=0;b.refresh=()=>{asked++;return r()}")
    ASKED="return [asked,document.querySelector('#notice:not([hidden]) p')?.textContent??'']"; NONE="return asked=0"
    await pull(f,wait=.05); r=await f.js("return ["+BAR+",asked]"); ok("long: checks, the bar stays from the pull on",r==[True,1],r); await asyncio.sleep(.8); r=await f.js(ASKED); ok("answered, once",r==[1,"No changes."] and not await f.js("return "+BAR),r)
    for name,do,want in(("short",dict(down=60),0),("from the header",dict(y=20),1),("up",dict(down=-150),0),("sideways",dict(down=90,across=150),0),("slanted",dict(down=110,across=60),1),("slow",dict(ms=900),1)):
      await f.js("scrollTo(0,0)"); await f.js(NONE); await pull(f,**do,wait=.6); r=await f.js("return [asked,location.hash]"); ok(f"pull {name}: {'checks' if want else 'nothing'}",r==[want,"#/films"],r); await asyncio.sleep(.3)
    await f.js("scrollTo(0,0)"); await f.js(NONE); await move(f,finger("a",150,300,(150,450)),finger("b",250,320,(250,470))); r=await f.js(ASKED); ok("two fingers: nothing",r[0]==0,r)
    await f.js("scrollTo(0,40)"); await asyncio.sleep(.2); await pull(f,200,wait=.6); r=await f.js(ASKED); ok("from below the top: nothing",r[0]==0,r)
    await f.js("scrollTo(0,0)"); await f.click("#libraries summary"); await pull(f,150,x=330,y=600,wait=.6); r=await f.js(ASKED); ok("in the list of libraries: nothing",r[0]==0,r); await f.js("document.getElementById('libraries').open=false"); await asyncio.sleep(.4)
    await f.js("scrollTo(0,0)"); await f.click("#sort summary"); await pull(f,150,x=250,y=200,wait=.6); r=await f.js(ASKED); ok("in the list of sorts: nothing",r[0]==0,r); await f.js("document.getElementById('sort').open=false"); await asyncio.sleep(.4)
    MOUSE="matchMedia('(any-pointer: fine)').matches"; r=await f.js("return ["+MOUSE+",document.getElementById('check').offsetWidth]"); ok("icon to check: only with a mouse",r[1]==(44 if r[0] else 0),r)
    await f.js(NONE); await f.js("document.getElementById('check').click()"); await asyncio.sleep(.6); r=await f.js(ASKED); ok("icon to check: asks once",r==[1,"No changes."],r); await f.js(NONE)
    GROWN="const e=document.getElementById('fetching');return [e.classList.contains('pulled'),+(+getComputedStyle(e,'::before').transform.slice(7).split(',')[0]).toFixed(2),document.querySelector('.head').offsetHeight]"; rest=(await f.js(GROWN))[2]
    held=lambda *to:f.cmd("input.performActions",context=f.ctx,actions=[dict(type="pointer",id="p",parameters=dict(pointerType="touch"),actions=[*([dict(type="pointerMove",x=200,y=300),dict(type="pointerDown",button=0)] if to[0]==300 else []),*[dict(type="pointerMove",x=200,y=y) for y in to]])])
    for to,want in(((300,340),.5),((400,),1),((320,),.25)): await held(*to); r=await f.js(GROWN); ok(f"the bar follows the finger: {want}",r==[True,want,rest],r); await f.shot(f"p-{want}")
    await f.js("scrollTo(0,30)"); await held(400); r=await f.js(GROWN); await f.cmd("input.releaseActions",context=f.ctx); await asyncio.sleep(.5); ok("scrolled meanwhile: over, nothing asked",not r[0] and (await f.js(ASKED))[0]==0,r)
    print([l for l in f.logs if '"core"' not in l])
run(main)
