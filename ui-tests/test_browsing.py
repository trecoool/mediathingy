# Browsing checks: scroll, history, search, sorts, layout, load errors.
import asyncio
from browser import FF
from checks import *
FIRST="const vis=()=>{const y=document.querySelector('.head').getBoundingClientRect().bottom;return [...document.querySelectorAll('.card')].filter(c=>c.getBoundingClientRect().bottom>y).map(c=>[c.dataset.id,Math.round(c.getBoundingClientRect().top)])[0]};"
P=FIRST+"return [scrollY,vis()]"
TOP="const c=document.querySelector('[data-id=\"'+CSS.escape(%s)+'\"]');return c&&Math.round(c.getBoundingClientRect().top)"
async def tab(f,i): await f.library(("films","series","shorts")[i-1])
async def main():
  async with FF() as f:
    await f.size(390,844,3); await f.go("index.html")
    ok("start opens first library",await f.js("return location.hash")=="#/films")
    d=await f.js("return [document.querySelectorAll('.card').length,document.querySelectorAll('*').length]"); ok("windowed",d[0]<60,d)
    await f.js("scrollTo(0,30000)"); await asyncio.sleep(.4); a=await f.js(P)
    await f.js("const c=[...document.querySelectorAll('.card')].find(c=>c.getBoundingClientRect().top>200);c.querySelector('a').id='tap'")
    await f.click("#tap"); b=await f.js("return [scrollY,document.querySelector('#title h1')?.textContent,document.getElementById('library').hidden]"); ok("open title",b[0]==0 and b[1] and b[2],b)
    await f.back(); ok("history back same place",await f.js(P)==a,a)
    await f.click("#tap"); await f.click(".back"); ok("Back link same place",await f.js(P)==a)
    await f.click("#tap"); await f.key("\uE00C"); ok("Escape same place",await f.js(P)==a)
    await f.back(1); ok("forward opens title",await f.js("return !document.getElementById('title').hidden"))
    await f.js("location.reload()"); await asyncio.sleep(1.5); ok("reload on title",b[1]==await f.js("return document.querySelector('#title h1')?.textContent"))
    await f.back(); await asyncio.sleep(.4); r=[await f.js("return scrollY"),[a[1][0],await f.js(TOP%J(a[1][0]))]]; ok("back after reload same place, below a whole header",r==a,(a,r))
    await f.size(844,390,3); await asyncio.sleep(.5); c=await f.js(TOP%J(a[1][0])); ok("rotation keeps title",c is not None and abs(c)<390,c)
    await f.size(390,844,3); await asyncio.sleep(.4); a=await f.js(P); h=await f.js("return history.length"); await tab(f,2)
    ok("library switch adds no history",await f.js("return [history.length,location.hash]")==[h,"#/series"]); await tab(f,1); ok("library return same place",await f.js(P)==a)
    await f.js("scrollTo(0,20000)"); await asyncio.sleep(.3); await f.click("#search"); y=await f.js("return document.getElementById('search').getBoundingClientRect().top")
    await f.key(*"breVONne ete"); r=await f.js("return [document.getElementById('count').textContent,document.getElementById('search').getBoundingClientRect().top,document.querySelector('.card-title').textContent]"); ok("accent search","Été" in r[2],r); ok("search field didn't move",abs(r[1]-y)<2); await f.shot("search")
    await f.key(*"zzz"); ok("no match",(await f.js("return document.getElementById('message').textContent")).startswith("No match")); await f.shot("nomatch")
    await f.click("#clear"); ok("clear button",await f.js("return document.getElementById('search').value===''&&document.getElementById('count').textContent==='1,300 titles'&&document.getElementById('clear').hidden"))
    r=await f.js("""const {SORTS,sorted}=await import('/sorts.js');const rows=await (await import('/backend.js')).backend.library('films');let good=0,slow=0;
      for(const by in SORTS)for(const direction of [1,-1]){const t=performance.now();const l=sorted(rows,{by,direction,seed:7});slow=Math.max(slow,performance.now()-t);const v=l.map(x=>SORTS[by].value(x,7));const i=v.findIndex(x=>x==null||x==='');good+=l.length===1300&&(i<0||v.slice(i).every(x=>x==null||x===''))}return [good,slow]"""); ok("10 sorts x 2, unknown last, slowest ms",r[0]==20,r)
    r=await f.js("""const {sorted}=await import('/sorts.js');const row=(title,sort='')=>({id:title,title,sort});
      const names=rows=>sorted(rows,{by:'name',direction:1}).map(x=>x.title);
      return names([row('Fog'),row('“The Echo”'),row('The “Delta”'),row('...Bay'),row("'Alder'"),row('Zed','"Cove'),row('9 Boats'),row('?!'),row('The …')])"""); ok("sort by name ignores punctuation in front",r[2:]==["9 Boats","'Alder'","...Bay","Zed","The “Delta”","“The Echo”","Fog"] and set(r[:2])=={"?!","The …"},r)
    await sort(f,"added"); SORT="const c=document.querySelector('#sort [aria-current]');return c.value+c.lastElementChild.textContent"; await tab(f,2); s=[await f.js(SORT),await f.js("return document.querySelector('.card-facts').textContent")]; await f.js("localStorage.setItem('sort:films','{}')")
    await f.js("location.reload()"); await asyncio.sleep(1.3); ok("reload keeps the library",await f.js("return location.hash+document.getElementById('name').textContent")=="#/seriesSeries"); await tab(f,1); ok("one sort for all, remembered, old entries gone",s[0]==await f.js(SORT)=="added↓" and "20" in s[1] and await f.js("return !Object.keys(localStorage).some(k=>k.startsWith('sort:'))"),s)
    r=await f.js("const {sorted}=await import('/sorts.js');return sorted(['b','C','a'].map(t=>({id:t,title:t})),{by:'critic',direction:-1}).map(x=>x.title)"); ok("sort without any value: by name",r==["a","b","C"],r)
    r=[]
    for i in(2,3,2): await sort(f,"random",0); await tab(f,i); r.append(await f.js("return [...document.querySelectorAll('.card')].slice(0,9).map(c=>c.dataset.id).join()"))
    ok("random keeps its order",r[0]==r[2] and r[0]); await sort(f,"added")
    await tab(f,3); ok("empty library",(await f.js("return document.getElementById('message').textContent")).startswith("Nothing here yet")); await f.shot("empty")
    await tab(f,1); await f.js("document.querySelector('.card a').focus()"); await f.key(*["\uE015"]*40,"\uE014")
    r=await f.js("const c=document.activeElement.closest('.card'),b=c.getBoundingClientRect();return [c.getAttribute('aria-posinset'),b.top>60&&b.bottom<=innerHeight]"); ok("arrow keys",r==["122",True],r); await f.shot("focus")
    o=await f.js("return ['here','grid'].map(id=>[...document.querySelectorAll('#'+id+' .card')].map(c=>+c.getAttribute('aria-posinset')))"); ok("document order",o[0] and all(x==sorted(x) for x in o))
    await f.key("\uE007"); await asyncio.sleep(.4); await f.key("\uE00C"); await asyncio.sleep(.4); ok("Enter, Escape, focus back",await f.js("return document.activeElement.closest('.card')?.getAttribute('aria-posinset')")=="122")
    await f.js("scrollTo(0,0)"); await asyncio.sleep(.3); r=await f.js("return [...document.querySelectorAll('.icons > a')].map(a=>[a.hash,a.title,a.getAttribute('aria-label').replace(/ \\(.*/,''),a.offsetWidth,a.offsetHeight])"); ok("icons: queue, then settings",r==[["#/:queue","Queue","Queue",44,44],["#/:settings","Settings","Settings",44,44]],r)
    for w,h in((390,844),(360,640),(768,1024),(1000,700),(1366,768),(1920,1080)):
      for p in("#/films","#/series"):
        await f.size(w,h); await f.go("index.html"+p)
        if p=="#/series": await f.js("location.hash=[...document.querySelectorAll('.card a')].find(a=>a.title.length>50)?.hash||document.querySelector('.card a').hash"); await asyncio.sleep(.5); await f.js("document.querySelectorAll('.group').forEach(d=>d.open=true)"); await asyncio.sleep(.3)
        r=await f.js(FIT); ok(f"overflow, targets {w} {p}",r[0]<=0 and not r[1],r)
    await f.size(390,844)
    for q,t in(("tauri.html","can't be opened"),("index.html?sample=fail","can't be opened"),("index.html?sample=empty","No libraries yet"),("index.html?sample=fail-library","can't be read"),("index.html?sample=fail-refresh","Couldn't check")):
      await f.go(q); await asyncio.sleep(.8); r=await f.js("return document.body.innerText"); ok(q,t in r and await f.js("return !!document.querySelector('a[href=\"#/:settings\"]')"),r[-120:].replace("\n"," ")); await f.shot("state-"+q.split("=")[-1].replace(".html",""))
    await f.go("index.html?sample=slow#/series"); ok("slow shows loading","Loading" in await f.js("return document.body.innerText"))
    await f.go("index.html?sample=fail-item#/films/films%2Fx"); ok("title error","can't be read" in await f.js("return document.body.innerText")); await f.click(".back"); await asyncio.sleep(.8); ok("leave from deep link",await f.js("return location.hash=='#/films'&&document.querySelectorAll('.card').length>0"))
    await f.go("index.html?sample=x#/films"); r=await f.js("const {backend:b}=await import('/backend.js'),i=b.item,wait=ms=>new Promise(r=>setTimeout(r,ms));b.item=async id=>{await wait(1000);return i(id)};location.hash=document.querySelector('.card a').hash;await wait(40);const opened=!document.getElementById('title').hidden;location.replace('#/films');await wait(500);return [opened,document.title,document.getElementById('title').childNodes.length]"); ok("title left at once: not drawn afterwards",r==[True,"Mediathingy",0],r)
    await f.go("index.html?sample=x#/%E0%A4/x"); ok("bad address",await f.js("return location.hash")=="#/films")
    await f.go("index.html?sample=slow,change#/films"); await asyncio.sleep(4.2); await f.js("scrollTo(0,25000)"); await asyncio.sleep(.3); a=await f.js(P); await asyncio.sleep(10)
    c=await f.js(TOP%J(a[1][0])); t=await f.js("return document.getElementById('count').textContent"); ok("background update keeps place",c==a[1][1] and t=="1,340 titles",(a,c,t))
    print([l for l in f.logs if '"core"' not in l])
run(main)
