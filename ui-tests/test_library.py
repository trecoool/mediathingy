# Library checks: button of the libraries, their order, the ones on this device first, facts of a title, preparing.
import asyncio
from browser import FF
from checks import *
# Parts of the header that touch each other, or go out of the screen.
APART="const r=[...document.querySelectorAll('#library h1,#libraries summary,#search,.icons>*')].filter(e=>e.offsetWidth).map(e=>[e.id||e.className||e.tagName,e.getBoundingClientRect()]);return r.flatMap(([a,x],i)=>[...(x.right>innerWidth||x.left<0?[a]:[]),...r.slice(i+1).filter(([,y])=>x.left<y.right-1&&y.left<x.right-1&&x.top<y.bottom-1&&y.top<x.bottom-1).map(([b])=>a+' '+b)])"
IDS="return [...document.querySelectorAll('.card')].map(c=>c.dataset.id)"
LONG="Animation for the youngest and those who watch along"
# Titles drawn in each grid, headings shown.
PARTS="return [...['#here','#grid'].map(g=>[...document.querySelectorAll(g+' .card')].map(c=>c.dataset.id)),[...document.querySelectorAll('#titles h2')].filter(h=>h.offsetHeight).map(h=>h.textContent)]"
BOTH=["On this device","Other titles"]
# Title of the row at the top of the screen, and its place.
ROW="const c=[...document.querySelectorAll('.grid-row')].find(r=>{const b=r.getBoundingClientRect();return b.top<=0&&b.bottom>0})?.firstChild;return [c.dataset.id,Math.round(c.getBoundingClientRect().top),c.closest('.grid').id]"
at=lambda id:f"const c=document.querySelector('.card[data-id=\"'+CSS.escape({J(id)})+'\"]');return c&&[c.dataset.id,Math.round(c.getBoundingClientRect().top),c.closest('.grid').id]"
async def search(f,q): await f.js(f"const s=document.getElementById('search');s.value={J(q)};s.dispatchEvent(new Event('input'))")
async def main():
  for light in(False,True):
    async with FF(light) as f:
      for w,h in((360,640),(390,844),(768,1024),(1000,700),(1366,768)):
        await f.size(w,h,2)
        for lib in("films",LONG):
          await f.go("index.html?sample=eight#/"+lib.replace(" ","%20")); await until(f,"document.getElementById('queue').offsetWidth"); await sort(f,"rating")
          r=await f.js(FIT); a=await f.js(APART); ok(f"library fit {w} {lib[:9]}",r[0]<=0 and not r[1] and not a,(r,a)); await f.shot(f"y-{'l' if light else 'd'}-{w}-{lib[:5]}")
  async with FF() as f:
    # button of the libraries
    await f.size(390,844,2); await f.go("index.html?sample=eight#/films"); r=await f.js("const b=document.querySelector('#libraries summary'),i=[...document.querySelectorAll('#libraries .menu-items button')];return [document.querySelector('#library h1').textContent,b.innerText,b.getAttribute('aria-label'),i.length,i.filter(b=>b.ariaCurrent).map(b=>b.value).join()]"); ok("heading and button",r==["Mediathingy","Films","Films, change library",8,"films"],r)
    await f.js("document.activeElement.blur()"); await f.js("document.querySelector('#libraries summary').focus()"); await f.key(" "); await f.key(*["\uE004"]*7,"\uE007"); await asyncio.sleep(.6); r=await f.js("return [location.hash,document.getElementById('name').textContent,document.activeElement.tagName,document.getElementById('libraries').open,document.querySelector('#libraries [aria-current]').value]"); ok("chosen by keyboard, focus kept",r==["#/series","Series","SUMMARY",False,"series"],r)
    BOX="const box=e=>{const r=(typeof e==='string'?document.querySelector(e):e).getBoundingClientRect();return [r.left,r.top,r.right,r.bottom].map(Math.round)};const all=[...document.querySelectorAll('#libraries .menu-items button')];"
    for w,h in((360,640),(390,844),(640,360),(1366,768)):
      await f.size(w,h,2)
      for lib in("films",LONG):
        await f.go("index.html?sample=eight#/"+lib.replace(" ","%20")); s=f"button {w} {lib[:9]}: "; r=await f.js(BOX+"const n=document.getElementById('name');return [box('#libraries'),n.scrollWidth>n.clientWidth]"); b=r[0]; side=28 if w>=700 else 14
        ok(s+"bottom right, long name cut",w-side-20<=b[2]<=w-side and b[3]==h-14 and b[3]-b[1]==48 and b[2]-b[0]<=w*.6+1 and r[1]==(lib==LONG),r)
        await f.click("#libraries summary"); r=await f.js(BOX+"const list=box('#libraries .menu-items'),b=all.map(box);return [b.every(x=>x[2]===box('#libraries')[2]&&x[3]-x[1]>=48&&x[0]>=0),b.every((x,i)=>!i||x[1]>=b[i-1][3]),list,all.map(b=>b.value).slice(-3),b[7][3]]"); ok(s+"list above, same edge, inside the screen",r[0] and r[1] and r[2][1]>=0 and r[2][3]<=b[1] and r[3]==["shorts","series","films"],r)
      if h==360: # the list scrolls, not the page behind
        y=await f.js("return scrollY"); r=await f.js(BOX+"return [box(all[0])[3]<0,box(all[7])[3]<=box('#libraries')[1]]"); ok("low window: open at its bottom",r==[True,True],r); await f.wheel(-4000,-4000,x=520,y=200); r=await f.js(BOX+"return [document.getElementById('libraries').open,scrollY,box(all[0])[1]>=0]"); ok("scrolled to its top",r==[True,y,True],r); await f.click("#libraries [value=Theatre]"); ok("and its last ones chosen",await f.js("return location.hash")=="#/Theatre")
    await f.size(390,844,2); await f.go("index.html?sample=eight#/films"); await f.js("scrollTo(0,1e7)"); await asyncio.sleep(.4); await f.js("scrollTo(0,1e7)"); await asyncio.sleep(.3); r=await f.js("return [Math.max(...[...document.querySelectorAll('.card')].map(c=>c.getBoundingClientRect().bottom)),document.getElementById('libraries').getBoundingClientRect().top]"); ok("last row clear of the button",r[0]<r[1],r)
    await f.js("scrollTo(0,0)"); await pull(f,wait=.7); r=await f.js(BOX+"return [box('#notice'),box('#libraries')]"); ok("notice above the button",r[0][3]<=r[1][1] and r[0][3]>0,r)
    for w,h,want in((390,844,True),(390,480,False),(1366,600,True)): await f.size(w,h,2); await f.js("document.getElementById('search').focus()"); await asyncio.sleep(.2); r=await f.js("return !!document.getElementById('libraries').offsetWidth"); await f.js("document.activeElement.blur()"); ok(f"typing at {w}x{h}: button {'there' if want else 'away'}",r==want and await f.js("return !!document.getElementById('libraries').offsetWidth"))
    await f.size(390,844,2); await f.js("document.querySelector('.card a').click()"); await asyncio.sleep(.6); r=await f.js("return [document.getElementById('libraries').offsetWidth,getComputedStyle(document.getElementById('notice')).bottom]"); ok("title page: no button, no room for it",r==[0,"14px"],r)
    await f.go("index.html?sample=partial"); await until(f,"document.querySelectorAll('.card').length",30); ok("one library: no button",await f.js("return !document.getElementById('libraries').offsetWidth&&getComputedStyle(document.documentElement).getPropertyValue('--foot')!=='62px'&&document.querySelector('#library h1').textContent==='Mediathingy'"))
    # order
    await f.go("index.html?sample=eight#/:settings"); await until(f,"document.querySelector('.ranked')"); B="document.querySelectorAll('.ranked')[%d].querySelectorAll('button')[%d]"
    await f.size(390,844,2)
    await f.js(B%(2,0)+".focus()"); await f.key(" "); r=await f.js("return document.activeElement.getAttribute('aria-label')"); ok("focus follows",r=="Move Short films up, 2 of 8",r)
    await f.key(" "); r=await f.js("return document.activeElement.getAttribute('aria-label')"); ok("at the top: focus on the other button",r=="Move Short films down, 1 of 8" and await f.js("return "+B%(0,0)+".disabled&&"+B%(7,1)+".disabled"),r)
    await f.click(".back"); await asyncio.sleep(.6); r=await f.js("return [location.hash,...[...document.querySelectorAll('#libraries .menu-items button')].slice(-3).map(o=>o.value)]"); ok("order applied, back to the library left",r==["#/films","series","films","shorts"],r)
    await f.js("localStorage.setItem('libraries','[\"series\"]')"); await f.go("blank.html"); await f.js("sessionStorage.clear()"); await f.go("index.html?sample=eight"); r=await f.js("return [location.hash,document.querySelectorAll('#libraries .menu-items button')[6].value]"); ok("start on the first, unknown ones last",r==["#/series","films"],r)
    await f.go("blank.html"); await f.go("index.html?sample=eight#/films"); ok("the address wins",await f.js("return location.hash")=="#/films"); await f.js("localStorage.clear()")
    # on this device
    TICKED="const {backend:b}=await import('/backend.js');const paths=Object.keys((await b.states()).videos);const all=await b.library('%s');const own=all.filter(r=>paths.some(p=>p.startsWith(r.id+'/')||p===r.id)).map(r=>r.id);"
    await f.size(1366,2400); await f.go("index.html?sample=x#/series"); await until(f,"document.getElementById('own').offsetHeight"); r=await f.js(PARTS); w=await f.js(TICKED%"series"+"const t=(await b.states()).titles;return [own.length,own.filter(id=>t[id]?.ticked<t[id]?.of).length,+document.querySelector('#here .card').ariaSetSize,+document.querySelector('#grid .card').ariaSetSize,[...document.querySelectorAll('#here .card')].every(c=>own.includes(c.dataset.id)),[...document.querySelectorAll('#grid .card')].some(c=>own.includes(c.dataset.id)),document.getElementById('count').textContent]")
    ok("the ticked first, partly included, each title in one of them",r[2]==BOTH and w[1]>0 and w[2]==w[0] and w[3]==64-w[0] and w[4:]==[True,False,"64 titles"],(r[2],w)); await f.shot("y-own")
    await f.js("[...document.querySelectorAll('#here .card a')].at(-1).focus()"); await f.key("\uE004"); a=await f.js("return [document.activeElement.closest('.card').ariaPosInSet,document.activeElement.closest('.grid').id]"); await f.cmd("input.performActions",context=f.ctx,actions=[dict(type="key",id="k",actions=[dict(type="keyDown",value="\uE008"),dict(type="keyDown",value="\uE004"),dict(type="keyUp",value="\uE004"),dict(type="keyUp",value="\uE008")])]); b=await f.js("return document.activeElement.closest('.grid').id"); ok("Tab from one to the other, and back",a==["1","grid"] and b=="here",(a,b))
    await f.library("films"); await search(f,"ta"); r=await f.js(PARTS); w=await f.js(TICKED%"films"+"const {matching:m}=await import('/sorts.js');const l=m(all,'ta');return [l.length,l.filter(r=>own.includes(r.id)).length,+document.querySelector('#here .card').ariaSetSize,+document.querySelector('#grid .card').ariaSetSize,document.getElementById('count').textContent]"); ok("search in both, count of both",r[2]==BOTH and 0<w[1]<w[0] and w[2]==w[1] and w[3]==w[0]-w[1] and w[4]==f"{w[0]} of 1,300",w)
    await f.js("location.reload()"); await asyncio.sleep(1.8); ok("search remembered",(await f.js(PARTS))[0]==r[0] and await text(f,"#count")==w[4])
    await search(f,"zzz"); r=await text(f,"#message"); ok("no match in either","No title here matches" in r and "Clear search" in r and not await f.js("return document.getElementById('titles').offsetHeight"),r); await f.js("document.querySelector('#message button').click()"); ok("all back",(await f.js(PARTS))[2]==BOTH and await text(f,"#count")=="1,300 titles")
    r=await f.js(PARTS); own=r[0]; other=r[1] or None
    await f.js("const {backend:b}=await import('/backend.js');const S=await import('/states.js');await S.untick([{kind:'v',path:(await b.item("+J(own[1])+")).groups[0].path}])"); extra=await f.js("const {backend:b}=await import('/backend.js');const S=await import('/states.js');for(const r of await b.library('films')){const g=(await b.item(r.id)).groups.find(g=>g.extra);if(g&&!S.known().titles[r.id]){await S.tick([{kind:'v',path:g.path}]);return r.id}}"); await asyncio.sleep(.3); ok("ticked, unticked: nothing moves",await f.js(PARTS)==r)
    await f.js("document.querySelector('.card a').click()"); await asyncio.sleep(.6); await f.back(); await asyncio.sleep(.3); r=await f.js(PARTS); n=await f.js("return +document.querySelector('#here .card').ariaSetSize"); ok("moved when opened again",own[1] not in r[0] and r[0][0]==own[0],r[0][:3])
    name=await f.js("return (await (await import('/backend.js')).backend.library('films')).find(r=>r.id==="+J(extra)+").title"); await search(f,name); r=await f.js(PARTS); ok("extras alone count",extra in r[0] and extra not in r[1],(extra,r)); await f.js("document.getElementById('clear').click()")
    await f.library("shorts"); ok("empty library","Nothing here yet" in await text(f,"#message") and (await f.js(PARTS))==[[],[],[]])
    await f.go("index.html?sample=eight#/Concerts"); await asyncio.sleep(.8); r=await f.js(PARTS); ok("nothing on this device: no section, no heading",r[0]==[] and len(r[1])>5 and r[2]==[] and await text(f,"#count")=="40 titles",r[2])
    await f.js("const {backend:b}=await import('/backend.js');const S=await import('/states.js');const u=[];for(const r of await b.library('Concerts'))for(const g of (await b.item(r.id)).groups)u.push({kind:'v',path:g.path});await S.tick(u)"); await f.library("films"); await f.library("Concerts"); r=await f.js(PARTS); ok("all of them on it: one heading",len(r[0])>5 and r[1:]==[[],["On this device"]] and await f.js("return document.querySelector('#here .card').ariaSetSize")=="40",r[1:]); await f.js("scrollTo(0,1e7)"); await asyncio.sleep(.4); ok("down to the last one",await f.js("return [...document.querySelectorAll('#here .card')].at(-1).ariaPosInSet")=="40")
    await f.go("index.html?sample=fail-setup#/films"); await asyncio.sleep(.8); r=await f.js(PARTS); ok("ticks not active: no section",r[0]==[] and r[1] and r[2]==[],r[2])
    await f.size(390,844,2)
    # states known late: the place is kept
    LATE="const {backend:b}=await import('/backend.js');const all=await b.library('films');const videos={};for(const id of [...[%s],...all.filter((r,i)=>i%%4===1&&r.id!==%s).map(r=>r.id)])videos[(await b.item(id)).groups[0].videos[0].path]={state:'here',percent:100,ticked:1,of:1};b.states=async()=>({folder:'',problem:'',free:1e9,queued:0,titles:{},groups:{},videos});document.dispatchEvent(new Event('visibilitychange'));await new Promise(r=>setTimeout(r,400))"
    for name,top,itself in(("in the middle",20000,False),("on a title that leaves",20000,True),("at the top",0,False)):
      await f.go("blank.html"); await f.js("sessionStorage.clear()"); await f.go("index.html?sample=fail-states#/films"); r=await f.js(PARTS); ok("not waited for",r[0]==[] and len(r[1])>5 and r[2]==[])
      await f.js(f"scrollTo(0,{top})"); await asyncio.sleep(.3); a=await f.js(ROW) if top else None; row=await f.js("return [...document.querySelectorAll('.grid-row')].find(r=>r.contains(document.elementFromPoint(100,300)))?[...document.querySelectorAll('.card a')].map(a=>a.closest('.card').dataset.id):[]")
      if top: await f.js("document.querySelector('.card[data-id=\"'+CSS.escape("+J(a[0])+")+'\"] a').focus({preventScroll:true})")
      await f.js(LATE%((J(a[0]) if itself else "",J(a[0])) if top else ("","''")) ); r=await f.js(PARTS)
      if not top: ok("late, at the top: the section appears, still at the top",r[2]==BOTH and await f.js("return scrollY")==0)
      elif itself: b=await f.js(ROW); i=row.index(a[0]); ok("late, on a title that leaves: the next ones keep its place",r[2] and b[2]=="grid" and b[1]==a[1] and abs(row.index(b[0])-i)<3,(a,b))
      else: b=await f.js(at(a[0])); ok("late, in the middle: same title at the same place, keyboard still on it",b==a and r[2]==BOTH and await f.js("return document.activeElement.closest('.card')?.dataset.id")==a[0],(a,b)); await f.shot("y-late")
    # width of the screen
    await f.go("blank.html"); await f.go("index.html?sample=x#/films"); await until(f,"document.getElementById('own').offsetHeight")
    HEAD="return document.querySelector('.head').offsetHeight"
    for top,id in((20000,"grid"),(4000,"here")):
      await f.js(f"scrollTo(0,{top})"); await asyncio.sleep(.3)
      for w,h in((844,390),(1366,768),(390,844)): a=await f.js(ROW)+[await f.js(HEAD)]; await f.size(w,h,2); await asyncio.sleep(.4); b=await f.js(at(a[0]))+[await f.js(HEAD)]; ok(f"{w} px wide, in {id}: same place under the header",a[2]==id==b[2] and abs(b[1]-b[3]-a[1]+a[3])<=1,(a,b))
    # title page
    await title(f,"x","films","d.cast.length>8&&d.imdb&&d.tagline&&d.studios.length+d.writers.length+d.countries.length>2"); r=await f.js("const {backend:b}=await import('/backend.js');const d=await b.item(decodeURIComponent(location.hash.split('/')[2]));const t=document.getElementById('title').innerText;return [document.querySelectorAll('.cast li').length,d.cast.length,document.querySelector('.cast + button').innerText,[d.tagline,...d.writers,...d.studios,...d.countries].every(x=>t.includes(x)),document.querySelector('.outside').href===`https://www.imdb.com/title/${d.imdb}/`,t.split(d.plot).length]"); ok("cast, credits, link, plot once",r[0]==8 and r[2]==f"All {r[1]}" and r[3] and r[4] and r[5]==2,r)
    await f.js("document.querySelector('.cast + button').click()"); r2=await f.js("return [document.querySelectorAll('.cast li').length,!document.querySelector('.cast + button'),document.activeElement===document.querySelectorAll('.cast li')[8].firstChild]"); ok("all the cast, focus on the next",r2==[r[1],True,True],r2)
    r=await f.js("const {backend:b}=await import('/backend.js');const real=b.visit;let asked='';b.visit=async a=>{asked=a;throw 'No app.'};const h=location.href;document.querySelector('.outside').click();await new Promise(r=>setTimeout(r,100));b.visit=real;return [asked.startsWith('https://www.imdb.com/title/tt'),location.href===h,document.querySelector('#notice p').textContent]"); ok("opened outside, failure told",r==[True,True,"No app."],r)
    await fit(f,"title, whole cast and link")
    await f.size(390,844,2); await title(f,"x","films","!d.imdb&&d.rating>0"); ok("no IMDb id: plain rating","★" in await text(f,".facts") and await f.js("return !document.querySelector('.outside')"))
    r=await f.js("const {videoSections:s}=await import('/groups.js');const g=(...p)=>[{path:'a',name:'',season:null,extra:false,poster:null,videos:p.map((plot,i)=>({path:'a/'+i,file:i+'.mkv',title:'',season:null,episode:null,plot,size:1}))}];const c=(...p)=>s({groups:g(...p),plot:'x'},null).filter(Boolean).map(n=>n.querySelectorAll('.row-plot').length)[0];return [c('x'),c('y'),c('x','x')]"); ok("plot left out only when single and the same",r==[0,1,2],r)
    # preparing
    await title(f,"scanning","films","!mark&&d.groups.length===1&&d.groups[0].videos.length===1"); await f.js("[...document.querySelectorAll('.title-ticks button')].find(b=>b.innerText.startsWith('Get')).click()"); ok("preparing",await until(f,"document.querySelector('.title-state').textContent==='Preparing'",4))
    await f.js("location.hash='#/:queue'"); await asyncio.sleep(1.4); r=await text(f,"#page"); q=await f.js("return document.getElementById('page').textContent"); ok("queue tells why, and its rules","checking its files first" in r and "Preparing" in r and "Waiting" not in r and all(t in q for t in("Files you removed, and files that don't exist on the main device","never queued again")),r); await f.shot("y-queue")
    await f.go("index.html?sample=stopped#/:queue"); await asyncio.sleep(1.4); ok("not scanning: not told","checking its files" not in await f.js("return document.getElementById('page').textContent"))
    await f.js("localStorage.clear()"); print([l for l in f.logs if '"core"' not in l])
run(main)
